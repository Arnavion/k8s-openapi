// Generated from definition io.k8s.api.authorization.v1.ConditionsMap

/// ConditionsMap represents a map of conditions, keyed by ID across all conditions, across all effects. The ConditionsMap must have at least one Allow condition or at least one Deny condition. It cannot contain more than 128 conditions in total. The conditions are evaluated against data available later, to determine whether the authorizer that authored the conditions allows or denies the request. If all conditions in the map evaluate to false, the final decision must be NoOpinion.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConditionsMap {
    /// allowConditions contains the conditions with Allow effect. If any such condition evaluates to true, the ConditionsMap as a whole must evaluate to Allow.
    pub allow_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>>,

    /// denyConditions contains the conditions with Deny effect. If any such condition evaluates to true or error, the ConditionsMap as a whole must evaluate to Deny.
    pub deny_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>>,

    /// noOpinionConditions contains the conditions with NoOpinion effect. If any such condition evaluates to true or error, the ConditionsMap as a whole must evaluate to NoOpinion.
    pub no_opinion_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>>,
}

impl crate::DeepMerge for ConditionsMap {
    fn merge_from(&mut self, other: Self) {
        crate::merge_strategies::list::map(
            &mut self.allow_conditions,
            other.allow_conditions,
            &[|lhs, rhs| lhs.id == rhs.id],
            |current_item, other_item| {
                crate::DeepMerge::merge_from(current_item, other_item);
            },
        );
        crate::merge_strategies::list::map(
            &mut self.deny_conditions,
            other.deny_conditions,
            &[|lhs, rhs| lhs.id == rhs.id],
            |current_item, other_item| {
                crate::DeepMerge::merge_from(current_item, other_item);
            },
        );
        crate::merge_strategies::list::map(
            &mut self.no_opinion_conditions,
            other.no_opinion_conditions,
            &[|lhs, rhs| lhs.id == rhs.id],
            |current_item, other_item| {
                crate::DeepMerge::merge_from(current_item, other_item);
            },
        );
    }
}

impl<'de> crate::serde::Deserialize<'de> for ConditionsMap {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_allow_conditions,
            Key_deny_conditions,
            Key_no_opinion_conditions,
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
                            "allowConditions" => Field::Key_allow_conditions,
                            "denyConditions" => Field::Key_deny_conditions,
                            "noOpinionConditions" => Field::Key_no_opinion_conditions,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = ConditionsMap;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("ConditionsMap")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_allow_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>> = None;
                let mut value_deny_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>> = None;
                let mut value_no_opinion_conditions: Option<std::vec::Vec<crate::api::authorization::v1::Condition>> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_allow_conditions => value_allow_conditions = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_deny_conditions => value_deny_conditions = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_no_opinion_conditions => value_no_opinion_conditions = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(ConditionsMap {
                    allow_conditions: value_allow_conditions,
                    deny_conditions: value_deny_conditions,
                    no_opinion_conditions: value_no_opinion_conditions,
                })
            }
        }

        deserializer.deserialize_struct(
            "ConditionsMap",
            &[
                "allowConditions",
                "denyConditions",
                "noOpinionConditions",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for ConditionsMap {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "ConditionsMap",
            self.allow_conditions.as_ref().map_or(0, |_| 1) +
            self.deny_conditions.as_ref().map_or(0, |_| 1) +
            self.no_opinion_conditions.as_ref().map_or(0, |_| 1),
        )?;
        if let Some(value) = &self.allow_conditions {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "allowConditions", value)?;
        }
        if let Some(value) = &self.deny_conditions {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "denyConditions", value)?;
        }
        if let Some(value) = &self.no_opinion_conditions {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "noOpinionConditions", value)?;
        }
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for ConditionsMap {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.authorization.v1.ConditionsMap".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "ConditionsMap represents a map of conditions, keyed by ID across all conditions, across all effects. The ConditionsMap must have at least one Allow condition or at least one Deny condition. It cannot contain more than 128 conditions in total. The conditions are evaluated against data available later, to determine whether the authorizer that authored the conditions allows or denies the request. If all conditions in the map evaluate to false, the final decision must be NoOpinion.",
            "type": "object",
            "properties": {
                "allowConditions": {
                    "description": "allowConditions contains the conditions with Allow effect. If any such condition evaluates to true, the ConditionsMap as a whole must evaluate to Allow.",
                    "type": "array",
                    "items": (__gen.subschema_for::<crate::api::authorization::v1::Condition>()),
                },
                "denyConditions": {
                    "description": "denyConditions contains the conditions with Deny effect. If any such condition evaluates to true or error, the ConditionsMap as a whole must evaluate to Deny.",
                    "type": "array",
                    "items": (__gen.subschema_for::<crate::api::authorization::v1::Condition>()),
                },
                "noOpinionConditions": {
                    "description": "noOpinionConditions contains the conditions with NoOpinion effect. If any such condition evaluates to true or error, the ConditionsMap as a whole must evaluate to NoOpinion.",
                    "type": "array",
                    "items": (__gen.subschema_for::<crate::api::authorization::v1::Condition>()),
                },
            },
        })
    }
}
