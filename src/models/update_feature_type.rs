// this file is @generated
use super::{
    feature_kind::FeatureKind, feature_value_type::FeatureValueType,
    limit_counted_by::LimitCountedBy, policy::Policy,
};

/// A merge patch of the type's fields that change; the others, sent, must read as they are.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateFeatureType {
    /// Fixed.
    pub counted_by: Option<Option<LimitCountedBy>>,

    /// Fixed.
    pub credit_unit: Option<Option<String>>,

    pub higher_is_better: Option<Option<bool>>,

    /// Fixed.
    pub metric: Option<Option<String>>,

    pub options: Option<Option<Vec<String>>>,

    pub ordered: Option<Option<bool>>,

    /// `null`: per subscription again.
    pub per_unit_of: Option<Option<String>>,

    pub policy: Option<Option<Policy>>,

    /// Fixed.
    pub r#type: Option<Option<FeatureKind>>,

    /// Fixed.
    pub value_type: Option<Option<FeatureValueType>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateFeatureType {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            counted_by: None,
            credit_unit: None,
            higher_is_better: None,
            metric: None,
            options: None,
            ordered: None,
            per_unit_of: None,
            policy: None,
            r#type: None,
            value_type: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `counted_by`.
    #[must_use]
    pub fn counted_by(mut self, counted_by: impl Into<LimitCountedBy>) -> Self {
        self.counted_by = Some(Some(counted_by.into()));
        self
    }

    /// Sends `counted_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_counted_by(mut self) -> Self {
        self.counted_by = Some(None);
        self
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(Some(credit_unit.into()));
        self
    }

    /// Sends `credit_unit` as `null`, clearing it.
    #[must_use]
    pub fn clear_credit_unit(mut self) -> Self {
        self.credit_unit = Some(None);
        self
    }

    /// Sets `higher_is_better`.
    #[must_use]
    pub fn higher_is_better(mut self, higher_is_better: impl Into<bool>) -> Self {
        self.higher_is_better = Some(Some(higher_is_better.into()));
        self
    }

    /// Sends `higher_is_better` as `null`, clearing it.
    #[must_use]
    pub fn clear_higher_is_better(mut self) -> Self {
        self.higher_is_better = Some(None);
        self
    }

    /// Sets `metric`.
    #[must_use]
    pub fn metric(mut self, metric: impl Into<String>) -> Self {
        self.metric = Some(Some(metric.into()));
        self
    }

    /// Sends `metric` as `null`, clearing it.
    #[must_use]
    pub fn clear_metric(mut self) -> Self {
        self.metric = Some(None);
        self
    }

    /// Sets `options`.
    #[must_use]
    pub fn options(mut self, options: impl Into<Vec<String>>) -> Self {
        self.options = Some(Some(options.into()));
        self
    }

    /// Sends `options` as `null`, clearing it.
    #[must_use]
    pub fn clear_options(mut self) -> Self {
        self.options = Some(None);
        self
    }

    /// Sets `ordered`.
    #[must_use]
    pub fn ordered(mut self, ordered: impl Into<bool>) -> Self {
        self.ordered = Some(Some(ordered.into()));
        self
    }

    /// Sends `ordered` as `null`, clearing it.
    #[must_use]
    pub fn clear_ordered(mut self) -> Self {
        self.ordered = Some(None);
        self
    }

    /// Sets `per_unit_of`.
    #[must_use]
    pub fn per_unit_of(mut self, per_unit_of: impl Into<String>) -> Self {
        self.per_unit_of = Some(Some(per_unit_of.into()));
        self
    }

    /// Sends `per_unit_of` as `null`, clearing it.
    #[must_use]
    pub fn clear_per_unit_of(mut self) -> Self {
        self.per_unit_of = Some(None);
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<Policy>) -> Self {
        self.policy = Some(Some(policy.into()));
        self
    }

    /// Sends `policy` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy(mut self) -> Self {
        self.policy = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<FeatureKind>) -> Self {
        self.r#type = Some(Some(r#type.into()));
        self
    }

    /// Sends `type` as `null`, clearing it.
    #[must_use]
    pub fn clear_type(mut self) -> Self {
        self.r#type = Some(None);
        self
    }

    /// Sets `value_type`.
    #[must_use]
    pub fn value_type(mut self, value_type: impl Into<FeatureValueType>) -> Self {
        self.value_type = Some(Some(value_type.into()));
        self
    }

    /// Sends `value_type` as `null`, clearing it.
    #[must_use]
    pub fn clear_value_type(mut self) -> Self {
        self.value_type = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateFeatureType {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("counted_by")?;
        let field_1 = fields.nullable("credit_unit")?;
        let field_2 = fields.nullable("higher_is_better")?;
        let field_3 = fields.nullable("metric")?;
        let field_4 = fields.nullable("options")?;
        let field_5 = fields.nullable("ordered")?;
        let field_6 = fields.nullable("per_unit_of")?;
        let field_7 = fields.nullable("policy")?;
        let field_8 = fields.nullable("type")?;
        let field_9 = fields.nullable("value_type")?;
        let rest = fields.rest()?;
        Ok(Self {
            counted_by: field_0,
            credit_unit: field_1,
            higher_is_better: field_2,
            metric: field_3,
            options: field_4,
            ordered: field_5,
            per_unit_of: field_6,
            policy: field_7,
            r#type: field_8,
            value_type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateFeatureType {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "counted_by", &self.counted_by)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "higher_is_better", &self.higher_is_better)?;
        crate::models::codec::put_some(out, "metric", &self.metric)?;
        crate::models::codec::put_some(out, "options", &self.options)?;
        crate::models::codec::put_some(out, "ordered", &self.ordered)?;
        crate::models::codec::put_some(out, "per_unit_of", &self.per_unit_of)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::put_some(out, "value_type", &self.value_type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateFeatureType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateFeatureType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
