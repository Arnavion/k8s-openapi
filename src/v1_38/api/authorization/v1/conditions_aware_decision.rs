// Generated from definition io.k8s.api.authorization.v1.ConditionsAwareDecision

/// ConditionsAwareDecision represents one authorizer's decision. It is an enum type, with variants described in ConditionsAwareDecisionType, plus a reason and error.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConditionsAwareDecision {
    /// allow represents an unconditional Allow decision. Must be non-null when type == "Allow", otherwise this field must be unset.
    pub allow: Option<crate::api::authorization::v1::UnconditionalDecision>,

    /// conditionsMap represents a conditional decision, modelled as a map of conditions. Must be non-null when type == "ConditionsMap", otherwise this field must be unset.
    pub conditions_map: Option<crate::api::authorization::v1::ConditionsMap>,

    /// deny represents an unconditional Deny decision. Must be non-null when type == "Deny", otherwise this field must be unset.
    pub deny: Option<crate::api::authorization::v1::UnconditionalDecision>,

    /// noOpinion represents an unconditional NoOpinion decision. Must be non-null when type == "NoOpinion", otherwise this field must be unset.
    pub no_opinion: Option<crate::api::authorization::v1::UnconditionalDecision>,

    /// type describes the type of the decision, and acts as an enum discriminator.
    pub type_: std::string::String,

    /// union forms an ordered tree of decisions, where the union decision is represented by an internal node, and all other decision types are leaf nodes. During evaluation, the leaf decisions are evaluated in depth-first order, until an Allow or Deny decision is found. The order of the decisions should match the order of the authorizers in the union authorizer for interpretability, but the authorizerName is the map key. At least one of the leaves must be of type ConditionsMap, as otherwise the union could be trivially reduced to just a single Allow/Deny/NoOpinion.
    ///
    /// Must have at least one element when type == "Union", otherwise this field must be unset.
    pub union: Option<std::vec::Vec<crate::api::authorization::v1::NamedConditionsAwareDecision>>,
}

impl crate::DeepMerge for ConditionsAwareDecision {
    fn merge_from(&mut self, other: Self) {
        crate::DeepMerge::merge_from(&mut self.allow, other.allow);
        crate::DeepMerge::merge_from(&mut self.conditions_map, other.conditions_map);
        crate::DeepMerge::merge_from(&mut self.deny, other.deny);
        crate::DeepMerge::merge_from(&mut self.no_opinion, other.no_opinion);
        crate::DeepMerge::merge_from(&mut self.type_, other.type_);
        crate::merge_strategies::list::map(
            &mut self.union,
            other.union,
            &[|lhs, rhs| lhs.authorizer_name == rhs.authorizer_name],
            |current_item, other_item| {
                crate::DeepMerge::merge_from(current_item, other_item);
            },
        );
    }
}

impl<'de> crate::serde::Deserialize<'de> for ConditionsAwareDecision {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error> where D: crate::serde::Deserializer<'de> {
        #[allow(non_camel_case_types)]
        enum Field {
            Key_allow,
            Key_conditions_map,
            Key_deny,
            Key_no_opinion,
            Key_type_,
            Key_union,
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
                            "allow" => Field::Key_allow,
                            "conditionsMap" => Field::Key_conditions_map,
                            "deny" => Field::Key_deny,
                            "noOpinion" => Field::Key_no_opinion,
                            "type" => Field::Key_type_,
                            "union" => Field::Key_union,
                            _ => Field::Other,
                        })
                    }
                }

                deserializer.deserialize_identifier(Visitor)
            }
        }

        struct Visitor;

        impl<'de> crate::serde::de::Visitor<'de> for Visitor {
            type Value = ConditionsAwareDecision;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("ConditionsAwareDecision")
            }

            fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error> where A: crate::serde::de::MapAccess<'de> {
                let mut value_allow: Option<crate::api::authorization::v1::UnconditionalDecision> = None;
                let mut value_conditions_map: Option<crate::api::authorization::v1::ConditionsMap> = None;
                let mut value_deny: Option<crate::api::authorization::v1::UnconditionalDecision> = None;
                let mut value_no_opinion: Option<crate::api::authorization::v1::UnconditionalDecision> = None;
                let mut value_type_: Option<std::string::String> = None;
                let mut value_union: Option<std::vec::Vec<crate::api::authorization::v1::NamedConditionsAwareDecision>> = None;

                while let Some(key) = crate::serde::de::MapAccess::next_key::<Field>(&mut map)? {
                    match key {
                        Field::Key_allow => value_allow = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_conditions_map => value_conditions_map = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_deny => value_deny = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_no_opinion => value_no_opinion = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_type_ => value_type_ = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Key_union => value_union = crate::serde::de::MapAccess::next_value(&mut map)?,
                        Field::Other => { let _: crate::serde::de::IgnoredAny = crate::serde::de::MapAccess::next_value(&mut map)?; },
                    }
                }

                Ok(ConditionsAwareDecision {
                    allow: value_allow,
                    conditions_map: value_conditions_map,
                    deny: value_deny,
                    no_opinion: value_no_opinion,
                    type_: value_type_.unwrap_or_default(),
                    union: value_union,
                })
            }
        }

        deserializer.deserialize_struct(
            "ConditionsAwareDecision",
            &[
                "allow",
                "conditionsMap",
                "deny",
                "noOpinion",
                "type",
                "union",
            ],
            Visitor,
        )
    }
}

impl crate::serde::Serialize for ConditionsAwareDecision {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error> where S: crate::serde::Serializer {
        let mut state = serializer.serialize_struct(
            "ConditionsAwareDecision",
            1 +
            self.allow.as_ref().map_or(0, |_| 1) +
            self.conditions_map.as_ref().map_or(0, |_| 1) +
            self.deny.as_ref().map_or(0, |_| 1) +
            self.no_opinion.as_ref().map_or(0, |_| 1) +
            self.union.as_ref().map_or(0, |_| 1),
        )?;
        if let Some(value) = &self.allow {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "allow", value)?;
        }
        if let Some(value) = &self.conditions_map {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "conditionsMap", value)?;
        }
        if let Some(value) = &self.deny {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "deny", value)?;
        }
        if let Some(value) = &self.no_opinion {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "noOpinion", value)?;
        }
        crate::serde::ser::SerializeStruct::serialize_field(&mut state, "type", &self.type_)?;
        if let Some(value) = &self.union {
            crate::serde::ser::SerializeStruct::serialize_field(&mut state, "union", value)?;
        }
        crate::serde::ser::SerializeStruct::end(state)
    }
}

#[cfg(feature = "schemars")]
impl crate::schemars::JsonSchema for ConditionsAwareDecision {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "io.k8s.api.authorization.v1.ConditionsAwareDecision".into()
    }

    fn json_schema(__gen: &mut crate::schemars::SchemaGenerator) -> crate::schemars::Schema {
        crate::schemars::json_schema!({
            "description": "ConditionsAwareDecision represents one authorizer's decision. It is an enum type, with variants described in ConditionsAwareDecisionType, plus a reason and error.",
            "type": "object",
            "properties": {
                "allow": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::authorization::v1::UnconditionalDecision>();
                    schema_obj.ensure_object().insert("description".into(), "allow represents an unconditional Allow decision. Must be non-null when type == \"Allow\", otherwise this field must be unset.".into());
                    schema_obj
                }),
                "conditionsMap": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::authorization::v1::ConditionsMap>();
                    schema_obj.ensure_object().insert("description".into(), "conditionsMap represents a conditional decision, modelled as a map of conditions. Must be non-null when type == \"ConditionsMap\", otherwise this field must be unset.".into());
                    schema_obj
                }),
                "deny": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::authorization::v1::UnconditionalDecision>();
                    schema_obj.ensure_object().insert("description".into(), "deny represents an unconditional Deny decision. Must be non-null when type == \"Deny\", otherwise this field must be unset.".into());
                    schema_obj
                }),
                "noOpinion": ({
                    let mut schema_obj = __gen.subschema_for::<crate::api::authorization::v1::UnconditionalDecision>();
                    schema_obj.ensure_object().insert("description".into(), "noOpinion represents an unconditional NoOpinion decision. Must be non-null when type == \"NoOpinion\", otherwise this field must be unset.".into());
                    schema_obj
                }),
                "type": {
                    "description": "type describes the type of the decision, and acts as an enum discriminator.",
                    "type": "string",
                },
                "union": {
                    "description": "union forms an ordered tree of decisions, where the union decision is represented by an internal node, and all other decision types are leaf nodes. During evaluation, the leaf decisions are evaluated in depth-first order, until an Allow or Deny decision is found. The order of the decisions should match the order of the authorizers in the union authorizer for interpretability, but the authorizerName is the map key. At least one of the leaves must be of type ConditionsMap, as otherwise the union could be trivially reduced to just a single Allow/Deny/NoOpinion.\n\nMust have at least one element when type == \"Union\", otherwise this field must be unset.",
                    "type": "array",
                    "items": (__gen.subschema_for::<crate::api::authorization::v1::NamedConditionsAwareDecision>()),
                },
            },
            "required": [
                "type",
            ],
        })
    }
}
