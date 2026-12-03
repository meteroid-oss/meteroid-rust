// this file is @generated
use super::{
    entitlement_check_limit_behavior::EntitlementCheckLimitBehavior, usage_limit_id::UsageLimitId,
};

/// Deprecated: customer usage limits were replaced by entitlement overrides; never returned.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementCheckLimit {
    pub behavior: EntitlementCheckLimitBehavior,

    /// The group the limit was evaluated for, when the limit is grouped.
    pub group: Option<std::collections::HashMap<String, String>>,

    pub has_access: bool,

    pub limit: rust_decimal::Decimal,

    pub remaining: rust_decimal::Decimal,

    pub usage_limit_id: UsageLimitId,

    pub used: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementCheckLimit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        behavior: impl Into<EntitlementCheckLimitBehavior>,
        has_access: bool,
        limit: rust_decimal::Decimal,
        remaining: rust_decimal::Decimal,
        usage_limit_id: impl Into<UsageLimitId>,
        used: rust_decimal::Decimal,
    ) -> Self {
        Self {
            behavior: behavior.into(),
            group: None,
            has_access,
            limit,
            remaining,
            usage_limit_id: usage_limit_id.into(),
            used,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementCheckLimit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("behavior")?;
        let field_1 = fields.optional("group")?;
        let field_2 = fields.required("has_access")?;
        let field_3 = fields.required("limit")?;
        let field_4 = fields.required("remaining")?;
        let field_5 = fields.required("usage_limit_id")?;
        let field_6 = fields.required("used")?;
        let rest = fields.rest()?;
        Ok(Self {
            behavior: field_0,
            group: field_1,
            has_access: field_2,
            limit: field_3,
            remaining: field_4,
            usage_limit_id: field_5,
            used: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementCheckLimit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("behavior", &self.behavior)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        out.put("has_access", &self.has_access)?;
        out.put("limit", &self.limit)?;
        out.put("remaining", &self.remaining)?;
        out.put("usage_limit_id", &self.usage_limit_id)?;
        out.put("used", &self.used)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementCheckLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementCheckLimit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
