// this file is @generated
use super::{
    customer_credit_grant::CustomerCreditGrant, customer_ref::CustomerRef, event_actor::EventActor,
    ledger_entry::LedgerEntry, wallet::Wallet,
};

/// Credit leaving a wallet: applied to an invoice, taken back by a credit note, or removed by hand.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletDebitedEventData {
    /// Who removed it by hand.
    pub actor: Option<EventActor>,

    /// The grant the credit left, as `GET /customers/{id_or_external_id}/credit-grants/{id}` reads it.
    pub credit_grant: CustomerCreditGrant,

    pub customer: CustomerRef,

    /// The movement, as `GET /customers/{id}/credit-ledger` lists it.
    pub ledger_entry: LedgerEntry,

    /// Why the credit left, as it was recorded.
    pub reason: String,

    /// The wallet after the movement, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletDebitedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_grant: CustomerCreditGrant,
        customer: CustomerRef,
        ledger_entry: LedgerEntry,
        reason: impl Into<String>,
        wallet: Wallet,
    ) -> Self {
        Self {
            actor: None,
            credit_grant,
            customer,
            ledger_entry,
            reason: reason.into(),
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletDebitedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("actor")?;
        let field_1 = fields.required("credit_grant")?;
        let field_2 = fields.required("customer")?;
        let field_3 = fields.required("ledger_entry")?;
        let field_4 = fields.required("reason")?;
        let field_5 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            actor: field_0,
            credit_grant: field_1,
            customer: field_2,
            ledger_entry: field_3,
            reason: field_4,
            wallet: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletDebitedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "actor", &self.actor)?;
        out.put("credit_grant", &self.credit_grant)?;
        out.put("customer", &self.customer)?;
        out.put("ledger_entry", &self.ledger_entry)?;
        out.put("reason", &self.reason)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletDebitedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletDebitedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
