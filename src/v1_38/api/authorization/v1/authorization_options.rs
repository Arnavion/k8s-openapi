// Generated from definition io.k8s.api.authorization.v1.AuthorizationOptions

/// AuthorizationOptions contains options for specifying the client's authorization abilities.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AuthorizationOptions {
    /// handledDecisionTypes specifies what decision types the client can handle in the context it is in. Currently valid values are: - \[Allow, Deny, NoOpinion\] (for conditions-unaware clients) or - \[Allow, Deny, NoOpinion, ConditionsMap, Union, ...\] (for conditions-aware clients) If the authorizer would like to return conditions, but the client does not opt in to handle those here,
    ///   the authorizer must fail closed to a safe unconditional decision
    ///   (Deny if any Deny conditions were present, otherwise NoOpinion).
    /// Order does not matter in this slice; set semantics should be used. The server does not reject unrecognized decision types, but focuses on whether the client supports a mode that the server does. All clients must support "classic", conditions-unaware authorization.
    pub handled_decision_types: std::vec::Vec<std::string::String>,
}

impl crate::DeepMerge for AuthorizationOptions {
    fn merge_from(&mut self, other: Self) {
        crate::merge_strategies::list::set(&mut self.handled_decision_types, other.handled_decision_types);
    }
}

impl<'de> crate::serde::Deserialize<'de> for AuthorizationOptions {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_handled_decision_types,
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
                            "handledDecisionTypes" => Field::Key_handled_decision_types,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = AuthorizationOptions;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("AuthorizationOptions")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_handled_decision_types: Option<std::vec::Vec<std::string::String>> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_handled_decision_types => value_handled_decision_types = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(AuthorizationOptions {
                    handled_decision_types: value_handled_decision_types.unwrap_or_default(),
                })
            }
        }

        deserializer.deserialize_struct(
            "AuthorizationOptions",
            &[
                "handledDecisionTypes",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for AuthorizationOptions {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "AuthorizationOptions",
            1,
        )?;
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "handledDecisionTypes", &self.handled_decision_types)?;
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for AuthorizationOptions {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.authorization.v1.AuthorizationOptions".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "AuthorizationOptions contains options for specifying the client's authorization abilities.",
            "type": "object",
            "properties": {
                "handledDecisionTypes": {
                    "description": "handledDecisionTypes specifies what decision types the client can handle in the context it is in. Currently valid values are: - [Allow, Deny, NoOpinion] (for conditions-unaware clients) or - [Allow, Deny, NoOpinion, ConditionsMap, Union, ...] (for conditions-aware clients) If the authorizer would like to return conditions, but the client does not opt in to handle those here,\n  the authorizer must fail closed to a safe unconditional decision\n  (Deny if any Deny conditions were present, otherwise NoOpinion).\nOrder does not matter in this slice; set semantics should be used. The server does not reject unrecognized decision types, but focuses on whether the client supports a mode that the server does. All clients must support \"classic\", conditions-unaware authorization.",
                    "type": "array",
                    "items": {
                        "type": "string",
                    },
                },
            },
            "required": [
                "handledDecisionTypes",
            ],
        })
    }
}
