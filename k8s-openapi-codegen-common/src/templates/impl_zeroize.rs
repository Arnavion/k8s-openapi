//! The registry of the fields that may hold secrets.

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

/// Whether the fields of the type must not be moved out, so that the type can implement `Drop`.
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
