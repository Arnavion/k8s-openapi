//! The registry of the fields that may hold secrets, and the impls that zeroize them.

/// The fields that may hold secrets, for a type given by its full definition path.
pub(crate) fn secret_fields(definition_path: &str) -> &'static [&'static str] {
    match definition_path {
        "io.k8s.api.authentication.v1.TokenRequestStatus" |
        "io.k8s.api.authentication.v1.TokenReviewSpec" => &["token"],
        "io.k8s.api.core.v1.Secret" => &["metadata", "data", "string_data"],
        "io.k8s.apimachinery.pkg.apis.meta.v1.ObjectMeta" => &["annotations"],
        _ => &[],
    }
}

/// Whether the type zeroizes its secrets on drop.
pub(crate) fn has_drop(type_name: &str, secret_fields: &[&str]) -> bool {
    // `ObjectMeta` belongs to every resource, so its fields must stay movable.
    !secret_fields.is_empty() && type_name != "ObjectMeta"
}

/// The shape of a field that may hold secrets.
pub(crate) enum SecretKind {
    Map,
    Scalar,
    Struct,
}

impl SecretKind {
    pub(crate) fn of(field: &super::Property<'_>) -> Self {
        match field.merge_type {
            crate::swagger20::MergeType::Map { .. } => Self::Map,
            _ if field.field_type_name.ends_with("::ObjectMeta") => Self::Struct,
            _ => Self::Scalar,
        }
    }
}

pub(crate) fn generate(
    mut writer: impl std::io::Write,
    type_name: &str,
    fields: &[super::Property<'_>],
    secret_fields: &[&str],
) -> Result<(), crate::Error> {
    use std::fmt::Write;

    if secret_fields.is_empty() {
        return Ok(());
    }

    let (trait_name, method_name) = if has_drop(type_name, secret_fields) { ("Drop", "drop") } else { ("zeroize::Zeroize", "zeroize") };

    let mut zeroize_body = String::new();
    for field in fields.iter().filter(|field| secret_fields.contains(&&*field.field_name)) {
        let field_name = &field.field_name;
        if let SecretKind::Map = SecretKind::of(field) {
            writeln!(zeroize_body, "        for value in self.{field_name}.iter_mut().flat_map(std::collections::BTreeMap::values_mut) {{")?;
            writeln!(zeroize_body, "            zeroize::Zeroize::zeroize(value);")?;
            writeln!(zeroize_body, "        }}")?;
        }
        else {
            writeln!(zeroize_body, "        zeroize::Zeroize::zeroize(&mut self.{field_name});")?;
        }
    }

    writeln!(
        writer,
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/impl_zeroize.rs")),
        type_name = type_name,
        trait_name = trait_name,
        method_name = method_name,
        zeroize_body = zeroize_body,
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_fields_of_known_definitions() {
        for (definition_path, expected) in [
            ("io.k8s.api.core.v1.Secret", &["metadata", "data", "string_data"][..]),
            ("io.k8s.api.authentication.v1.TokenRequestStatus", &["token"][..]),
            ("io.k8s.api.authentication.v1.TokenReviewSpec", &["token"][..]),
            ("io.k8s.apimachinery.pkg.apis.meta.v1.ObjectMeta", &["annotations"][..]),
        ] {
            assert_eq!(secret_fields(definition_path), expected, "{definition_path} has unexpected secret fields");
        }
    }

    #[test]
    fn no_secret_fields_for_same_name_in_other_path() {
        let definition_path = "com.example.v1.Secret";
        assert!(secret_fields(definition_path).is_empty(), "{definition_path} should not have secret fields");
    }
}
