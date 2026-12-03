// this file is @generated
use super::{customer_id::CustomerId, event_id::EventId, event_type::EventType};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletBalanceLowEvent {
    /// The balance when it fell below `threshold`, in minor units: the wallet's `balance`, all
    /// its credit on account net of the unbilled usage it pays, including credit that belongs to
    /// a subscription or is limited to usage or products. Sent once per crossing, for the lowest
    /// threshold crossed; it re-arms once the balance is back at the threshold. Because that
    /// credit counts here and not in `wallet.depleted`, a wallet can be depleted without this
    /// event firing.
    pub balance: i64,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when the amounts are in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// The part of `balance` that pays any charge of any subscription: what automatic top-ups
    /// refill and `wallet.depleted` watches. Absent on events recorded before it was reported.
    pub shared_balance: Option<i64>,

    /// The low-balance threshold crossed, in the same minor units.
    pub threshold: i64,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletBalanceLowEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        balance: i64,
        customer_id: impl Into<CustomerId>,
        threshold: i64,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            balance,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            customer_id: customer_id.into(),
            shared_balance: None,
            threshold,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletBalanceLowEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("balance")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("credit_unit_precision")?;
        let field_3 = fields.optional("currency")?;
        let field_4 = fields.required("customer_id")?;
        let field_5 = fields.optional("shared_balance")?;
        let field_6 = fields.required("threshold")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("timestamp")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            balance: field_0,
            credit_unit: field_1,
            credit_unit_precision: field_2,
            currency: field_3,
            customer_id: field_4,
            shared_balance: field_5,
            threshold: field_6,
            id: field_7,
            timestamp: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletBalanceLowEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("balance", &self.balance)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "shared_balance", &self.shared_balance)?;
        out.put("threshold", &self.threshold)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletBalanceLowEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletBalanceLowEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
