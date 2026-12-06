// this file is @generated
use super::{
    credit_note_ref::CreditNoteRef, customer_ref::CustomerRef, invoice_ref::InvoiceRef,
    payment_transaction_id::PaymentTransactionId, wallet::Wallet,
};

/// Credit left unrecovered was taken back since. Amounts in minor units of the wallet.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletCreditRecoveredEventData {
    pub cause: String,

    pub credit_note: Option<CreditNoteRef>,

    pub credit_recovered: i64,

    pub credit_unrecovered_total: i64,

    pub customer: CustomerRef,

    pub invoice: Option<InvoiceRef>,

    pub payment: Option<PaymentTransactionId>,

    /// The wallet, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletCreditRecoveredEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cause: impl Into<String>,
        credit_recovered: i64,
        credit_unrecovered_total: i64,
        customer: CustomerRef,
        wallet: Wallet,
    ) -> Self {
        Self {
            cause: cause.into(),
            credit_note: None,
            credit_recovered,
            credit_unrecovered_total,
            customer,
            invoice: None,
            payment: None,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletCreditRecoveredEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cause")?;
        let field_1 = fields.optional("credit_note")?;
        let field_2 = fields.required("credit_recovered")?;
        let field_3 = fields.required("credit_unrecovered_total")?;
        let field_4 = fields.required("customer")?;
        let field_5 = fields.optional("invoice")?;
        let field_6 = fields.optional("payment")?;
        let field_7 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            cause: field_0,
            credit_note: field_1,
            credit_recovered: field_2,
            credit_unrecovered_total: field_3,
            customer: field_4,
            invoice: field_5,
            payment: field_6,
            wallet: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletCreditRecoveredEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cause", &self.cause)?;
        crate::models::codec::put_some(out, "credit_note", &self.credit_note)?;
        out.put("credit_recovered", &self.credit_recovered)?;
        out.put("credit_unrecovered_total", &self.credit_unrecovered_total)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        crate::models::codec::put_some(out, "payment", &self.payment)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletCreditRecoveredEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletCreditRecoveredEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
