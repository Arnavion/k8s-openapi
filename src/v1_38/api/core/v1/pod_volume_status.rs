// Generated from definition io.k8s.api.core.v1.PodVolumeStatus

/// PodVolumeStatus represents the status of an individual volume used by a pod.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PodVolumeStatus {
    /// healthStatus contains health reported by the CSI node plugin for this volume on the pod's node. Populated by the kubelet. This is an alpha field and requires enabling the CSIVolumeHealth feature gate.
    pub health_status: Option<crate::api::core::v1::VolumeHealthStatus>,

    /// hostPhase represents the host-level preparation phase of the volume: Pending, HostMounted, Unmounting. Currently populated only for node-local ephemeral volume types supported for dynamic updates (configMap, secret, projected, emptyDir, and image). This is an alpha field and requires enabling the DynamicNodeLocalEphemeralVolumes feature gate.
    pub host_phase: Option<std::string::String>,

    /// name matches an entry in pod.spec.volumes, or the name of a dynamically removed volume that is still unmounting on the node.
    pub name: std::string::String,
}

impl crate::DeepMerge for PodVolumeStatus {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.health_status, other.health_status);
        crate::DeepMerge::merge_from(&mut self.host_phase, other.host_phase);
        crate::DeepMerge::merge_from(&mut self.name, other.name);
    }
}

impl<'de> crate::serde::Deserialize<'de> for PodVolumeStatus {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_health_status,
            Key_host_phase,
            Key_name,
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
                            "healthStatus" => Field::Key_health_status,
                            "hostPhase" => Field::Key_host_phase,
                            "name" => Field::Key_name,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = PodVolumeStatus;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("PodVolumeStatus")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_health_status: Option<crate::api::core::v1::VolumeHealthStatus> = None;
                let mut value_host_phase: Option<std::string::String> = None;
                let mut value_name: Option<std::string::String> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_health_status => value_health_status = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_host_phase => value_host_phase = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_name => value_name = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(PodVolumeStatus {
                    health_status: value_health_status,
                    host_phase: value_host_phase,
                    name: value_name.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_struct(
            "PodVolumeStatus",
            &[
                "healthStatus",
                "hostPhase",
                "name",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for PodVolumeStatus {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "PodVolumeStatus",
            1 +
            self.health_status.as_ref().map_or(0, |_| 1) +
            self.host_phase.as_ref().map_or(0, |_| 1),
        )?;
        if let Some(value) = &self.health_status {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "healthStatus", value)?;
        }
        if let Some(value) = &self.host_phase {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "hostPhase", value)?;
        }
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "name", &self.name)?;
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for PodVolumeStatus {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.core.v1.PodVolumeStatus".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "PodVolumeStatus represents the status of an individual volume used by a pod.",
            "type": "object",
            "properties": {
                "healthStatus": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::core::v1::VolumeHealthStatus>();
                    schema_obj.ensure_object().insert("description".into(), "healthStatus contains health reported by the CSI node plugin for this volume on the pod's node. Populated by the kubelet. This is an alpha field and requires enabling the CSIVolumeHealth feature gate.".into());
                    schema_obj
                }),
                "hostPhase": {
                    "description": "hostPhase represents the host-level preparation phase of the volume: Pending, HostMounted, Unmounting. Currently populated only for node-local ephemeral volume types supported for dynamic updates (configMap, secret, projected, emptyDir, and image). This is an alpha field and requires enabling the DynamicNodeLocalEphemeralVolumes feature gate.",
                    "type": "string",
                },
                "name": {
                    "description": "name matches an entry in pod.spec.volumes, or the name of a dynamically removed volume that is still unmounting on the node.",
                    "type": "string",
                },
            },
            "required": [
                "name",
            ],
        })
    }
}
