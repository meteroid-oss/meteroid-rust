// this file is @generated
use super::{
    spend_limit_action::SpendLimitAction, spend_limit_id::SpendLimitId,
    spend_limit_set_by::SpendLimitSetBy, spend_limit_status::SpendLimitStatus,
};

/// Alerts on the usage charges of a customer's current billing periods in one currency, at
/// percentages of an amount. Meteroid never stops usage nor charges anything for a limit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimit {
    pub action: SpendLimitAction,

    /// In minor units of the currency.
    pub amount: i64,

    /// Archived: it no longer alerts.
    pub archived: bool,

    /// When it was archived; none on a live limit.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// When `spend` was last measured.
    pub as_of: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// ISO 4217.
    pub currency: String,

    /// The limit's id.
    pub id: SpendLimitId,

    /// Whether the customer receives its alerts by email.
    pub notify_customer: bool,

    /// When the earliest of those periods ends, resetting part or all of the spend.
    pub resets_at: Option<chrono::NaiveDate>,

    pub set_by: SpendLimitSetBy,

    /// Usage charges of the current billing periods of the customer's subscriptions in the
    /// currency, usage not invoiced yet included, in minor units. Absent until first measured.
    pub spend: Option<i64>,

    pub status: SpendLimitStatus,

    /// Whole percents of the amount at which an alert is sent, ascending (`["50", "80"]`);
    /// reaching the amount always sends one.
    pub threshold_percents: Vec<String>,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Send it back as `expected_version` to change the limit.
    pub version: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SpendLimit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        action: impl Into<SpendLimitAction>,
        amount: i64,
        archived: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        id: impl Into<SpendLimitId>,
        notify_customer: bool,
        set_by: impl Into<SpendLimitSetBy>,
        status: impl Into<SpendLimitStatus>,
        threshold_percents: Vec<String>,
        updated_at: chrono::DateTime<chrono::Utc>,
        version: i32,
    ) -> Self {
        Self {
            action: action.into(),
            amount,
            archived,
            archived_at: None,
            as_of: None,
            created_at,
            currency: currency.into(),
            id: id.into(),
            notify_customer,
            resets_at: None,
            set_by: set_by.into(),
            spend: None,
            status: status.into(),
            threshold_percents,
            updated_at,
            version,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SpendLimit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("action")?;
        let field_1 = fields.required("amount")?;
        let field_2 = fields.required("archived")?;
        let field_3 = fields.optional("archived_at")?;
        let field_4 = fields.optional("as_of")?;
        let field_5 = fields.required("created_at")?;
        let field_6 = fields.required("currency")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("notify_customer")?;
        let field_9 = fields.optional("resets_at")?;
        let field_10 = fields.required("set_by")?;
        let field_11 = fields.optional("spend")?;
        let field_12 = fields.required("status")?;
        let field_13 = fields.required("threshold_percents")?;
        let field_14 = fields.required("updated_at")?;
        let field_15 = fields.required("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            archived: field_2,
            archived_at: field_3,
            as_of: field_4,
            created_at: field_5,
            currency: field_6,
            id: field_7,
            notify_customer: field_8,
            resets_at: field_9,
            set_by: field_10,
            spend: field_11,
            status: field_12,
            threshold_percents: field_13,
            updated_at: field_14,
            version: field_15,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SpendLimit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("action", &self.action)?;
        out.put("amount", &self.amount)?;
        out.put("archived", &self.archived)?;
        out.put("archived_at", &self.archived_at)?;
        crate::models::codec::put_some(out, "as_of", &self.as_of)?;
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("id", &self.id)?;
        out.put("notify_customer", &self.notify_customer)?;
        crate::models::codec::put_some(out, "resets_at", &self.resets_at)?;
        out.put("set_by", &self.set_by)?;
        crate::models::codec::put_some(out, "spend", &self.spend)?;
        out.put("status", &self.status)?;
        out.put("threshold_percents", &self.threshold_percents)?;
        out.put("updated_at", &self.updated_at)?;
        out.put("version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SpendLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SpendLimit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
