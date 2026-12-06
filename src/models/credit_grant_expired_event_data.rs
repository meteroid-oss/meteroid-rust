// this file is @generated
use super::{
    customer_credit_grant::CustomerCreditGrant, customer_ref::CustomerRef,
    grant_lapse_reason::GrantLapseReason, ledger_entry::LedgerEntry,
};

/// What was left of a grant lapsed: it expired, or the subscription it was for ended.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditGrantExpiredEventData {
    /// The grant, as `GET /customers/{id_or_external_id}/credit-grants/{id}` reads it.
    pub credit_grant: CustomerCreditGrant,

    pub customer: CustomerRef,

    /// In minor units of the wallet.
    pub expired_amount: i64,

    pub expired_at: chrono::DateTime<chrono::Utc>,

    /// The lapse, as `GET /customers/{id}/credit-ledger` lists it.
    pub ledger_entry: LedgerEntry,

    pub reason: GrantLapseReason,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditGrantExpiredEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_grant: CustomerCreditGrant,
        customer: CustomerRef,
        expired_amount: i64,
        expired_at: chrono::DateTime<chrono::Utc>,
        ledger_entry: LedgerEntry,
        reason: impl Into<GrantLapseReason>,
    ) -> Self {
        Self {
            credit_grant,
            customer,
            expired_amount,
            expired_at,
            ledger_entry,
            reason: reason.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditGrantExpiredEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_grant")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("expired_amount")?;
        let field_3 = fields.required("expired_at")?;
        let field_4 = fields.required("ledger_entry")?;
        let field_5 = fields.required("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_grant: field_0,
            customer: field_1,
            expired_amount: field_2,
            expired_at: field_3,
            ledger_entry: field_4,
            reason: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditGrantExpiredEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_grant", &self.credit_grant)?;
        out.put("customer", &self.customer)?;
        out.put("expired_amount", &self.expired_amount)?;
        out.put("expired_at", &self.expired_at)?;
        out.put("ledger_entry", &self.ledger_entry)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditGrantExpiredEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditGrantExpiredEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
