// this file is @generated
use super::{customer_id::CustomerId, event_id::EventId, event_type::EventType};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpEvent {
    /// The charge in minor units of `currency`: the credit it would have added, or for a credit
    /// unit wallet the price of those credits in the customer's currency. When the credits could
    /// not be priced (no selling price), the credits themselves, with `currency` the unit code. On
    /// a suspension after a top-up payment was refunded or disputed: that payment's top-up.
    pub amount: i64,

    /// Failed charges in a row, this one included.
    pub consecutive_failures: i32,

    /// The currency charged (ISO 4217), or the credit unit code when the credits had no price.
    pub currency: String,

    pub customer_id: CustomerId,

    /// May carry payment provider detail.
    pub error: String,

    /// Set on `wallet.auto_top_up_suspended`: when it was suspended.
    pub suspended_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        consecutive_failures: i32,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        error: impl Into<String>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            amount,
            consecutive_failures,
            currency: currency.into(),
            customer_id: customer_id.into(),
            error: error.into(),
            suspended_at: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUpEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("consecutive_failures")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer_id")?;
        let field_4 = fields.required("error")?;
        let field_5 = fields.optional("suspended_at")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("timestamp")?;
        let field_8 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            consecutive_failures: field_1,
            currency: field_2,
            customer_id: field_3,
            error: field_4,
            suspended_at: field_5,
            id: field_6,
            timestamp: field_7,
            r#type: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("consecutive_failures", &self.consecutive_failures)?;
        out.put("currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("error", &self.error)?;
        crate::models::codec::put_some(out, "suspended_at", &self.suspended_at)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
