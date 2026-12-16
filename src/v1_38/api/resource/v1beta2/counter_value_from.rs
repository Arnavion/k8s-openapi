// Generated from definition io.k8s.api.resource.v1beta2.CounterValueFrom

/// CounterValueFrom looks up the requested capacity value in a ResourceClaim via the capacity name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CounterValueFrom {
    /// capacityName is the name of a capacity that can be requested in a ResourceClaim. The counter value then defines a capacity that is shared between devices, in contrast to the per-device capacity defined in the device's capacity map. Typically a capacity is either shared or per-device, but it is also valid to use the same capacity name in both places. Requests then need to be satisfied by both.
    ///
    /// If this name has no domain prefix, the driver name from the ResourceSlice is used as the domain when matching against capacity requests.
    pub capacity_name: std::string::String,
}

impl crate::DeepMerge for CounterValueFrom {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.capacity_name, other.capacity_name);
    }
}

impl<'de> crate::serde::Deserialize<'de> for CounterValueFrom {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_capacity_name,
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
                            "capacityName" => Field::Key_capacity_name,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = CounterValueFrom;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("CounterValueFrom")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_capacity_name: Option<std::string::String> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_capacity_name => value_capacity_name = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(CounterValueFrom {
                    capacity_name: value_capacity_name.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_struct(
            "CounterValueFrom",
            &[
                "capacityName",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for CounterValueFrom {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "CounterValueFrom",
            1,
        )?;
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "capacityName", &self.capacity_name)?;
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for CounterValueFrom {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.resource.v1beta2.CounterValueFrom".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "CounterValueFrom looks up the requested capacity value in a ResourceClaim via the capacity name.",
            "type": "object",
            "properties": {
                "capacityName": {
                    "description": "capacityName is the name of a capacity that can be requested in a ResourceClaim. The counter value then defines a capacity that is shared between devices, in contrast to the per-device capacity defined in the device's capacity map. Typically a capacity is either shared or per-device, but it is also valid to use the same capacity name in both places. Requests then need to be satisfied by both.\n\nIf this name has no domain prefix, the driver name from the ResourceSlice is used as the domain when matching against capacity requests.",
                    "type": "string",
                },
            },
            "required": [
                "capacityName",
            ],
        })
    }
}
