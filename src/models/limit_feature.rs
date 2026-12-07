// this file is @generated
use super::{limit_counted_by::LimitCountedBy, policy::Policy};

/// A limit on usage.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitFeature {
    pub counted_by: LimitCountedBy,

    /// `credits` only: the credit unit whose balance is the limit, by code (id or code on input).
    pub credit_unit: Option<String>,

    /// `events` only: the metric counted, by code (id or code on input).
    pub metric: Option<String>,

    /// A managed quantity, by code (id or code on input): the limit is then per unit a
    /// subscription holds ("5 projects per seat"), as an add-on's rows count per instance.
    pub per_unit_of: Option<String>,

    /// Always read; on create, left out: `{resets: billing_cycle, at_limit: deny}` from events,
    /// `{resets: never, at_limit: deny_new}` by the app and from credits (`allow_and_bill` from
    /// credits outside the Enterprise edition). From credits, `at_limit` is `deny_new` (deny
    /// access at zero, Enterprise edition: `credit_deny_needs_enterprise` otherwise) or
    /// `allow_and_bill` (allow overage: usage priced in the unit is invoiced past zero); the
    /// features counted from one credit unit make the same choice (`credit_rule_disagreement`
    /// otherwise).
    pub policy: Option<Policy>,

    /// `limit`: names this variant of `FeatureType`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LimitFeature {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(counted_by: impl Into<LimitCountedBy>) -> Self {
        Self {
            counted_by: counted_by.into(),
            credit_unit: None,
            metric: None,
            per_unit_of: None,
            policy: None,
            r#type: "limit".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }

    /// Sets `metric`.
    #[must_use]
    pub fn metric(mut self, metric: impl Into<String>) -> Self {
        self.metric = Some(metric.into());
        self
    }

    /// Sets `per_unit_of`.
    #[must_use]
    pub fn per_unit_of(mut self, per_unit_of: impl Into<String>) -> Self {
        self.per_unit_of = Some(per_unit_of.into());
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<Policy>) -> Self {
        self.policy = Some(policy.into());
        self
    }
}

impl crate::models::codec::Decode for LimitFeature {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("counted_by")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("metric")?;
        let field_3 = fields.optional("per_unit_of")?;
        let field_4 = fields.optional("policy")?;
        let field_5 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            counted_by: field_0,
            credit_unit: field_1,
            metric: field_2,
            per_unit_of: field_3,
            policy: field_4,
            r#type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LimitFeature {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("counted_by", &self.counted_by)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "metric", &self.metric)?;
        crate::models::codec::put_some(out, "per_unit_of", &self.per_unit_of)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LimitFeature {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LimitFeature {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
