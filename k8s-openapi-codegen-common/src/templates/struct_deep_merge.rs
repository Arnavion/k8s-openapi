pub(crate) fn generate(
    mut writer: impl std::io::Write,
    type_name: &str,
    generics: super::Generics<'_>,
    fields: &[super::Property<'_>],
    map_namespace: &impl crate::MapNamespace,
    secret_fields: &[&str],
) -> Result<(), crate::Error> {
    use std::fmt::Write;

    let local = crate::map_namespace_local_to_string(map_namespace)?;

    let type_generics_type = generics.type_part.map_or_default(|part| format!("<{part}>"));
    let type_generics_where = generics.where_part.map_or_default(|part| format!(" where {part}"));

    let has_drop = super::impl_zeroize::has_drop(type_name, secret_fields);
    let other_mut = if has_drop { "mut " } else { "" };

    let mut merge_body = String::new();
    for field in fields {
        let super::Property { field_name, merge_type, required, .. } = field;

        let other_name = match required {
            _ if !has_drop => format!("other.{field_name}"),
            super::PropertyRequired::Required { is_default: false } => format!("other.{field_name}.clone()"),
            _ => format!("core::mem::take(&mut other.{field_name})"),
        };

        let secret_kind = secret_fields.contains(&&**field_name).then(|| super::impl_zeroize::SecretKind::of(field));

        if let Some(super::impl_zeroize::SecretKind::Scalar) = secret_kind {
            writeln!(merge_body, r#"        #[cfg(feature = "zeroize")]"#)?;
            if let super::PropertyRequired::Optional = required {
                writeln!(merge_body, "        if other.{field_name}.is_some() {{")?;
                writeln!(merge_body, "            zeroize::Zeroize::zeroize(&mut self.{field_name});")?;
                writeln!(merge_body, "        }}")?;
            }
            else {
                writeln!(merge_body, "        zeroize::Zeroize::zeroize(&mut self.{field_name});")?;
            }
        }

        generate_field(
            &mut merge_body,
            &local,
            &format!("&mut self.{field_name}"),
            &other_name,
            merge_type,
            8,
            matches!(secret_kind, Some(super::impl_zeroize::SecretKind::Map)),
        )?;
    }

    writeln!(
        writer,
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/struct_deep_merge.rs")),
        local = local,
        type_name = type_name,
        type_generics_type = type_generics_type,
        type_generics_where = type_generics_where,
        merge_body = merge_body,
        other_mut = other_mut,
    )?;

    Ok(())
}

fn generate_field(
    writer: &mut impl std::fmt::Write,
    local: &str,
    self_name: &str,
    other_name: &str,
    merge_type: &crate::swagger20::MergeType,
    indent: usize,
    zeroize_items: bool,
) -> Result<(), crate::Error> {
    const S: &str = "";

    match merge_type {
        crate::swagger20::MergeType::Default => writeln!(
            writer,
            "{S:indent$}{local}DeepMerge::merge_from({self_name}, {other_name});",
        )?,

        crate::swagger20::MergeType::List {
            strategy: crate::swagger20::KubernetesListType::Atomic,
            keys: _,
            item_merge_type: _,
        } => writeln!(
            writer,
            "{S:indent$}{local}merge_strategies::list::atomic({self_name}, {other_name});",
        )?,

        crate::swagger20::MergeType::List {
            strategy: crate::swagger20::KubernetesListType::Map,
            keys,
            item_merge_type,
        } => {
            writeln!(writer, "{S:indent$}{local}merge_strategies::list::map(")?;
            writeln!(writer, "{S:indent$}    {self_name},")?;
            writeln!(writer, "{S:indent$}    {other_name},")?;
            writeln!(
                writer,
                "{S:indent$}    &[{keys}],",
                keys = keys.iter().map(|k| format!("|lhs, rhs| lhs.{k} == rhs.{k}", k = crate::get_rust_ident(k))).collect::<Vec<_>>().join(", "),
            )?;
            writeln!(writer, "{S:indent$}    |current_item, other_item| {{")?;
            generate_field(writer, local, "current_item", "other_item", item_merge_type, indent + 8, false)?;
            writeln!(writer, "{S:indent$}    }},")?;
            writeln!(writer, "{S:indent$});")?;
        },

        crate::swagger20::MergeType::List {
            strategy: crate::swagger20::KubernetesListType::Set,
            keys: _,
            item_merge_type: _,
        } => writeln!(
            writer,
            "{S:indent$}{local}merge_strategies::list::set({self_name}, {other_name});",
        )?,

        crate::swagger20::MergeType::Map {
            strategy: crate::swagger20::KubernetesMapType::Granular,
            value_merge_type,
        } => {
            writeln!(
                writer,
                "{S:indent$}{local}merge_strategies::map::granular({self_name}, {other_name}, |current_item, other_item| {{",
            )?;
            if zeroize_items {
                writeln!(writer, r#"{S:indent$}    #[cfg(feature = "zeroize")]"#)?;
                writeln!(writer, "{S:indent$}    zeroize::Zeroize::zeroize(current_item);")?;
            }
            generate_field(writer, local, "current_item", "other_item", value_merge_type, indent + 4, false)?;
            writeln!(writer, "{S:indent$}}});")?;
        },

        crate::swagger20::MergeType::Map {
            strategy: crate::swagger20::KubernetesMapType::Atomic,
            value_merge_type: _,
        } => writeln!(
            writer,
            "{S:indent$}{local}merge_strategies::map::atomic({self_name}, {other_name});",
        )?,
    }

    Ok(())
}
