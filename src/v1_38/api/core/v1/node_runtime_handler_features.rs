// Generated from definition io.k8s.api.core.v1.NodeRuntimeHandlerFeatures

/// NodeRuntimeHandlerFeatures is a set of features implemented by the runtime handler.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeRuntimeHandlerFeatures {
    /// cgroupNamespaces is set to true if the runtime handler supports specifying whether to use the host cgroup namespace for privileged and non-privileged containers.
    pub cgroup_namespaces: Option<bool>,

    /// recursiveReadOnlyMounts is set to true if the runtime handler supports RecursiveReadOnlyMounts.
    pub recursive_read_only_mounts: Option<bool>,

    /// userNamespaces is set to true if the runtime handler supports UserNamespaces, including for volumes.
    pub user_namespaces: Option<bool>,
}

impl crate::DeepMerge for NodeRuntimeHandlerFeatures {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.cgroup_namespaces, other.cgroup_namespaces);
        crate::DeepMerge::merge_from(&mut self.recursive_read_only_mounts, other.recursive_read_only_mounts);
        crate::DeepMerge::merge_from(&mut self.user_namespaces, other.user_namespaces);
    }
}

impl<'de> crate::serde::Deserialize<'de> for NodeRuntimeHandlerFeatures {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_cgroup_namespaces,
            Key_recursive_read_only_mounts,
            Key_user_namespaces,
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
                            "cgroupNamespaces" => Field::Key_cgroup_namespaces,
                            "recursiveReadOnlyMounts" => Field::Key_recursive_read_only_mounts,
                            "userNamespaces" => Field::Key_user_namespaces,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = NodeRuntimeHandlerFeatures;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("NodeRuntimeHandlerFeatures")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_cgroup_namespaces: Option<bool> = None;
                let mut value_recursive_read_only_mounts: Option<bool> = None;
                let mut value_user_namespaces: Option<bool> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_cgroup_namespaces => value_cgroup_namespaces = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_recursive_read_only_mounts => value_recursive_read_only_mounts = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_user_namespaces => value_user_namespaces = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(NodeRuntimeHandlerFeatures {
                    cgroup_namespaces: value_cgroup_namespaces,
                    recursive_read_only_mounts: value_recursive_read_only_mounts,
                    user_namespaces: value_user_namespaces,
                })
            }
        }

        deserializer.deserialize_struct(
            "NodeRuntimeHandlerFeatures",
            &[
                "cgroupNamespaces",
                "recursiveReadOnlyMounts",
                "userNamespaces",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for NodeRuntimeHandlerFeatures {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "NodeRuntimeHandlerFeatures",
            self.cgroup_namespaces.as_ref().map_or(0, |_| 1) +
            self.recursive_read_only_mounts.as_ref().map_or(0, |_| 1) +
            self.user_namespaces.as_ref().map_or(0, |_| 1),
        )?;
        if let Some(value) = &self.cgroup_namespaces {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "cgroupNamespaces", value)?;
        }
        if let Some(value) = &self.recursive_read_only_mounts {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "recursiveReadOnlyMounts", value)?;
        }
        if let Some(value) = &self.user_namespaces {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "userNamespaces", value)?;
        }
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for NodeRuntimeHandlerFeatures {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.core.v1.NodeRuntimeHandlerFeatures".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "NodeRuntimeHandlerFeatures is a set of features implemented by the runtime handler.",
            "type": "object",
            "properties": {
                "cgroupNamespaces": {
                    "description": "cgroupNamespaces is set to true if the runtime handler supports specifying whether to use the host cgroup namespace for privileged and non-privileged containers.",
                    "type": "boolean",
                },
                "recursiveReadOnlyMounts": {
                    "description": "recursiveReadOnlyMounts is set to true if the runtime handler supports RecursiveReadOnlyMounts.",
                    "type": "boolean",
                },
                "userNamespaces": {
                    "description": "userNamespaces is set to true if the runtime handler supports UserNamespaces, including for volumes.",
                    "type": "boolean",
                },
            },
        })
    }
}
