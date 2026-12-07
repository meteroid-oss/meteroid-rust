// this file is @generated
use super::{
    customer_credit_grant::CustomerCreditGrant, customer_ref::CustomerRef, wallet::Wallet,
};

/// A grant not in effect yet was dated again, as the trial its offer counts from moved; no credit
/// moved.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditGrantUpdatedEventData {
    /// The grant, as `GET /customers/{id_or_external_id}/credit-grants/{id}` reads it.
    pub credit_grant: CustomerCreditGrant,

    pub customer: CustomerRef,

    /// When its credit becomes usable, as dated again.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// When its credit expires, as dated again; absent when it never does.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The wallet, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditGrantUpdatedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_grant: CustomerCreditGrant,
        customer: CustomerRef,
        effective_at: chrono::DateTime<chrono::Utc>,
        wallet: Wallet,
    ) -> Self {
        Self {
            credit_grant,
            customer,
            effective_at,
            expires_at: None,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditGrantUpdatedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_grant")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("effective_at")?;
        let field_3 = fields.optional("expires_at")?;
        let field_4 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_grant: field_0,
            customer: field_1,
            effective_at: field_2,
            expires_at: field_3,
            wallet: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditGrantUpdatedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_grant", &self.credit_grant)?;
        out.put("customer", &self.customer)?;
        out.put("effective_at", &self.effective_at)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditGrantUpdatedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditGrantUpdatedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
