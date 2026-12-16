// Generated from definition io.k8s.api.authorization.v1.NamedConditionsAwareDecision

/// NamedConditionsAwareDecision is a named ConditionsAwareDecision, returned by a unioned authorizer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedConditionsAwareDecision {
    /// authorizerName details the name of the authorizer that authored the condition, such that the right Decision can be paired with the right authorizer when evaluating the conditions, even across API server replicas. The name must be stable over time. This name must be unique within a given union authorizer, not necessarily globally.
    pub authorizer_name: std::string::String,

    /// decision carries the inner decision returned from the authorizer.
    pub decision: crate::api::authorization::v1::ConditionsAwareDecision,
}

impl crate::DeepMerge for NamedConditionsAwareDecision {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.authorizer_name, other.authorizer_name);
        crate::DeepMerge::merge_from(&mut self.decision, other.decision);
    }
}

impl<'de> crate::serde::Deserialize<'de> for NamedConditionsAwareDecision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_authorizer_name,
            Key_decision,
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
                            "authorizerName" => Field::Key_authorizer_name,
                            "decision" => Field::Key_decision,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = NamedConditionsAwareDecision;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("NamedConditionsAwareDecision")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_authorizer_name: Option<std::string::String> = None;
                let mut value_decision: Option<crate::api::authorization::v1::ConditionsAwareDecision> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_authorizer_name => value_authorizer_name = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_decision => value_decision = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(NamedConditionsAwareDecision {
                    authorizer_name: value_authorizer_name.unwrap_or_default(),
                    decision: value_decision.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_struct(
            "NamedConditionsAwareDecision",
            &[
                "authorizerName",
                "decision",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for NamedConditionsAwareDecision {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "NamedConditionsAwareDecision",
            2,
        )?;
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "authorizerName", &self.authorizer_name)?;
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "decision", &self.decision)?;
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for NamedConditionsAwareDecision {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.authorization.v1.NamedConditionsAwareDecision".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "NamedConditionsAwareDecision is a named ConditionsAwareDecision, returned by a unioned authorizer.",
            "type": "object",
            "properties": {
                "authorizerName": {
                    "description": "authorizerName details the name of the authorizer that authored the condition, such that the right Decision can be paired with the right authorizer when evaluating the conditions, even across API server replicas. The name must be stable over time. This name must be unique within a given union authorizer, not necessarily globally.",
                    "type": "string",
                },
                "decision": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::authorization::v1::ConditionsAwareDecision>();
                    schema_obj.ensure_object().insert("description".into(), "decision carries the inner decision returned from the authorizer.".into());
                    schema_obj
                }),
            },
            "required": [
                "authorizerName",
                "decision",
            ],
        })
    }
}
