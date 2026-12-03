// this file is @generated
use super::{customer_id::CustomerId, event_id::EventId, event_type::EventType};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpCapReachedEvent {
    /// What the suppressed top-up would have charged, tax included once it was quoted (before
    /// tax when the cap stopped it before then). Caps are always money: for a credit unit wallet,
    /// `currency` is the customer's currency.
    pub attempted_amount: i64,

    /// The cap, tax included, in minor units of `currency`.
    pub cap: i64,

    /// The currency the cap and the charge are in (ISO 4217).
    pub currency: String,

    pub customer_id: CustomerId,

    /// `DAILY` (rolling day) or `MONTHLY` (calendar month, UTC).
    pub period: String,

    /// End of the capped period.
    pub period_end: chrono::DateTime<chrono::Utc>,

    /// Start of the capped period.
    pub period_start: chrono::DateTime<chrono::Utc>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpCapReachedEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        attempted_amount: i64,
        cap: i64,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        period: impl Into<String>,
        period_end: chrono::DateTime<chrono::Utc>,
        period_start: chrono::DateTime<chrono::Utc>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            attempted_amount,
            cap,
            currency: currency.into(),
            customer_id: customer_id.into(),
            period: period.into(),
            period_end,
            period_start,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUpCapReachedEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attempted_amount")?;
        let field_1 = fields.required("cap")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer_id")?;
        let field_4 = fields.required("period")?;
        let field_5 = fields.required("period_end")?;
        let field_6 = fields.required("period_start")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("timestamp")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            attempted_amount: field_0,
            cap: field_1,
            currency: field_2,
            customer_id: field_3,
            period: field_4,
            period_end: field_5,
            period_start: field_6,
            id: field_7,
            timestamp: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpCapReachedEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("attempted_amount", &self.attempted_amount)?;
        out.put("cap", &self.cap)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("period", &self.period)?;
        out.put("period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpCapReachedEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpCapReachedEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
