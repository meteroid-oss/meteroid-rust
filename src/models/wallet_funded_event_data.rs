// this file is @generated
use super::{
    customer_credit_grant::CustomerCreditGrant, customer_ref::CustomerRef,
    grant_source::GrantSource, ledger_entry::LedgerEntry, wallet::Wallet,
};

/// Credit added to a wallet: a purchase, a top-up, a plan's credit, a coupon, a credit note, a
/// grant by hand, or what a voided invoice gave back.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletFundedEventData {
    /// The grant credited, as `GET /customers/{id_or_external_id}/credit-grants/{id}` reads it.
    pub credit_grant: CustomerCreditGrant,

    pub customer: CustomerRef,

    /// The movement, as `GET /customers/{id}/credit-ledger` lists it.
    pub ledger_entry: LedgerEntry,

    /// Why the credit came in: the grant's source, or what gave a draw back (`credit_note`;
    /// `adjustment` for a voided invoice, or a usage settlement returning what it drew).
    pub source: GrantSource,

    /// The wallet after the movement, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletFundedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_grant: CustomerCreditGrant,
        customer: CustomerRef,
        ledger_entry: LedgerEntry,
        source: impl Into<GrantSource>,
        wallet: Wallet,
    ) -> Self {
        Self {
            credit_grant,
            customer,
            ledger_entry,
            source: source.into(),
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletFundedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_grant")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("ledger_entry")?;
        let field_3 = fields.required("source")?;
        let field_4 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_grant: field_0,
            customer: field_1,
            ledger_entry: field_2,
            source: field_3,
            wallet: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletFundedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_grant", &self.credit_grant)?;
        out.put("customer", &self.customer)?;
        out.put("ledger_entry", &self.ledger_entry)?;
        out.put("source", &self.source)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletFundedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletFundedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
