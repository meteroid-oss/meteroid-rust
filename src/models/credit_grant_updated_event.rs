// this file is @generated
use super::{
    credit_applies_to::CreditAppliesTo, credit_grant_id::CreditGrantId, customer_id::CustomerId,
    event_id::EventId, event_type::EventType,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditGrantUpdatedEvent {
    /// The products whose charges the grant pays; empty when it pays every product.
    pub applicable_product_ids: Vec<String>,

    /// What the grant pays: ALL any charge, USAGE only usage charges.
    pub applies_to: CreditAppliesTo,

    pub credit_grant_id: CreditGrantId,

    /// The credit unit (its code) the grant is in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`.
    pub credit_unit_precision: Option<i32>,

    /// Absent when the grant is in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// When the grant's credit becomes usable.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// When its credit expires; null when it never does.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The subscription the grant belongs to: it pays only that subscription's charges. Null when
    /// it pays any of the customer's subscriptions.
    pub subscription_id: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditGrantUpdatedEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applicable_product_ids: Vec<String>,
        applies_to: impl Into<CreditAppliesTo>,
        credit_grant_id: impl Into<CreditGrantId>,
        customer_id: impl Into<CustomerId>,
        effective_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            applicable_product_ids,
            applies_to: applies_to.into(),
            credit_grant_id: credit_grant_id.into(),
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            customer_id: customer_id.into(),
            effective_at,
            expires_at: None,
            subscription_id: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditGrantUpdatedEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applicable_product_ids")?;
        let field_1 = fields.required("applies_to")?;
        let field_2 = fields.required("credit_grant_id")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.optional("credit_unit_precision")?;
        let field_5 = fields.optional("currency")?;
        let field_6 = fields.required("customer_id")?;
        let field_7 = fields.required("effective_at")?;
        let field_8 = fields.optional("expires_at")?;
        let field_9 = fields.optional("subscription_id")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("timestamp")?;
        let field_12 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            applicable_product_ids: field_0,
            applies_to: field_1,
            credit_grant_id: field_2,
            credit_unit: field_3,
            credit_unit_precision: field_4,
            currency: field_5,
            customer_id: field_6,
            effective_at: field_7,
            expires_at: field_8,
            subscription_id: field_9,
            id: field_10,
            timestamp: field_11,
            r#type: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditGrantUpdatedEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applicable_product_ids", &self.applicable_product_ids)?;
        out.put("applies_to", &self.applies_to)?;
        out.put("credit_grant_id", &self.credit_grant_id)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("effective_at", &self.effective_at)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditGrantUpdatedEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditGrantUpdatedEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
