// Generated from definition io.k8s.api.core.v1.SecurityProfileOCI

/// SecurityProfileOCI references a security profile stored as an artifact in an OCI registry, with an optional base profile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SecurityProfileOCI {
    /// baseProfile optionally specifies the base profile that the container runtime merges with the OCI profile. The effective profile permits an operation only if both permit it. When omitted, the container runtime default profile is the base; a Localhost base profile takes its place.
    pub base_profile: Option<crate::api::core::v1::SecurityProfileOCIBase>,

    /// ref is the OCI reference of the profile. It must be a digest-pinned reference in canonical form, registry/repository@\<algorithm\>:\<digest\>, with the registry spelled out (for example docker.io/library/profile, not profile or docker.io/profile). Tags are rejected. The digest algorithm must be sha256, sha384, or sha512. The maximum length is 1024 characters. Pull secrets are assembled in the same way as for the container image by looking up node credentials, service account image pull secrets, and pod spec image pull secrets.
    pub ref_: std::string::String,
}

impl crate::DeepMerge for SecurityProfileOCI {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.base_profile, other.base_profile);
        crate::DeepMerge::merge_from(&mut self.ref_, other.ref_);
    }
}

impl<'de> crate::serde::Deserialize<'de> for SecurityProfileOCI {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_base_profile,
            Key_ref_,
            Other,
        }

        impl<'de> crate::serde::Deserialize<'de> for Field {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
                struct Visitor;

                impl crate::serde::de::Visitor<'_> for Visitor {
                    type Value = Field;

                    fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                        f.write_str("field identifier")
                    }

                    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E> where E: crate::serde::de::Error {
                        Ok(match v {
                            "baseProfile" => Field::Key_base_profile,
                            "ref" => Field::Key_ref_,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = SecurityProfileOCI;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("SecurityProfileOCI")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_base_profile: Option<crate::api::core::v1::SecurityProfileOCIBase> = None;
                let mut value_ref_: Option<std::string::String> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_base_profile => value_base_profile = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_ref_ => value_ref_ = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(SecurityProfileOCI {
                    base_profile: value_base_profile,
                    ref_: value_ref_.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_struct(
            "SecurityProfileOCI",
            &[
                "baseProfile",
                "ref",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for SecurityProfileOCI {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "SecurityProfileOCI",
            1 +
            self.base_profile.as_ref().map_or(0, |_| 1),
        )?;
        if let Some(value) = &self.base_profile {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "baseProfile", value)?;
        }
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "ref", &self.ref_)?;
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for SecurityProfileOCI {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.core.v1.SecurityProfileOCI".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "SecurityProfileOCI references a security profile stored as an artifact in an OCI registry, with an optional base profile.",
            "type": "object",
            "properties": {
                "baseProfile": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::core::v1::SecurityProfileOCIBase>();
                    schema_obj.ensure_object().insert("description".into(), "baseProfile optionally specifies the base profile that the container runtime merges with the OCI profile. The effective profile permits an operation only if both permit it. When omitted, the container runtime default profile is the base; a Localhost base profile takes its place.".into());
                    schema_obj
                }),
                "ref": {
                    "description": "ref is the OCI reference of the profile. It must be a digest-pinned reference in canonical form, registry/repository@<algorithm>:<digest>, with the registry spelled out (for example docker.io/library/profile, not profile or docker.io/profile). Tags are rejected. The digest algorithm must be sha256, sha384, or sha512. The maximum length is 1024 characters. Pull secrets are assembled in the same way as for the container image by looking up node credentials, service account image pull secrets, and pod spec image pull secrets.",
                    "type": "string",
                },
            },
            "required": [
                "ref",
            ],
        })
    }
}
