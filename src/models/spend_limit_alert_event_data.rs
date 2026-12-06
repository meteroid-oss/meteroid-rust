// this file is @generated
use super::{customer_ref::CustomerRef, spend_limit_id::SpendLimitId};

/// A customer's usage charges reached a percentage of a spend limit
/// (`spend_limit.threshold_reached`), the limit itself (`spend_limit.reached`), or fell back under
/// it (`spend_limit.cleared`). Amounts in minor units of `currency`. Meteroid never stops usage:
/// `action` says what the limit's owner wants your product to do.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitAlertEventData {
    pub action: String,

    pub amount: i64,

    pub as_of: chrono::DateTime<chrono::Utc>,

    pub currency: String,

    pub customer: CustomerRef,

    pub exact: bool,

    /// When the earliest current billing period ends; absent without an active subscription.
    pub resets_at: Option<chrono::NaiveDate>,

    pub set_by: String,

    /// Usage charges of the current billing periods, usage not invoiced yet included.
    pub spend: i64,

    pub spend_limit: SpendLimitId,

    /// The percent of the limit reached, `"100"` the limit itself.
    pub threshold_percent: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SpendLimitAlertEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        action: impl Into<String>,
        amount: i64,
        as_of: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        customer: CustomerRef,
        exact: bool,
        set_by: impl Into<String>,
        spend: i64,
        spend_limit: impl Into<SpendLimitId>,
        threshold_percent: rust_decimal::Decimal,
    ) -> Self {
        Self {
            action: action.into(),
            amount,
            as_of,
            currency: currency.into(),
            customer,
            exact,
            resets_at: None,
            set_by: set_by.into(),
            spend,
            spend_limit: spend_limit.into(),
            threshold_percent,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SpendLimitAlertEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("action")?;
        let field_1 = fields.required("amount")?;
        let field_2 = fields.required("as_of")?;
        let field_3 = fields.required("currency")?;
        let field_4 = fields.required("customer")?;
        let field_5 = fields.required("exact")?;
        let field_6 = fields.optional("resets_at")?;
        let field_7 = fields.required("set_by")?;
        let field_8 = fields.required("spend")?;
        let field_9 = fields.required("spend_limit")?;
        let field_10 = fields.required("threshold_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            as_of: field_2,
            currency: field_3,
            customer: field_4,
            exact: field_5,
            resets_at: field_6,
            set_by: field_7,
            spend: field_8,
            spend_limit: field_9,
            threshold_percent: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SpendLimitAlertEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("action", &self.action)?;
        out.put("amount", &self.amount)?;
        out.put("as_of", &self.as_of)?;
        out.put("currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        out.put("exact", &self.exact)?;
        crate::models::codec::put_some(out, "resets_at", &self.resets_at)?;
        out.put("set_by", &self.set_by)?;
        out.put("spend", &self.spend)?;
        out.put("spend_limit", &self.spend_limit)?;
        out.put("threshold_percent", &self.threshold_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SpendLimitAlertEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SpendLimitAlertEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
