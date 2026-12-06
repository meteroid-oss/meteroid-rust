// this file is @generated
use super::{
    credit_unit_ref::CreditUnitRef, invoice_ref::InvoiceRef,
    payment_transaction_id::PaymentTransactionId, top_up_status::TopUpStatus,
};

/// Where a top-up stands; `wallet.funded` reports its credit granted.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TopUp {
    /// Credit bought, in minor units of `currency`, or of `credit_unit` when set.
    pub amount: i64,

    /// Charged, tax included, in minor units of `currency`; absent until a charge is made.
    pub charged_amount: Option<i64>,

    /// Where the customer pays, while it waits for them.
    pub checkout_url: Option<String>,

    /// The credit unit bought; absent for currency credit.
    pub credit_unit: Option<CreditUnitRef>,

    /// The money it is paid in.
    pub currency: String,

    /// The invoice documenting the purchase.
    pub invoice: Option<InvoiceRef>,

    /// The payment charged; absent until a charge is made.
    pub payment_transaction: Option<PaymentTransactionId>,

    /// Where it stands.
    pub status: TopUpStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TopUp {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, currency: impl Into<String>, status: impl Into<TopUpStatus>) -> Self {
        Self {
            amount,
            charged_amount: None,
            checkout_url: None,
            credit_unit: None,
            currency: currency.into(),
            invoice: None,
            payment_transaction: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TopUp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("charged_amount")?;
        let field_2 = fields.optional("checkout_url")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.optional("invoice")?;
        let field_6 = fields.optional("payment_transaction")?;
        let field_7 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            charged_amount: field_1,
            checkout_url: field_2,
            credit_unit: field_3,
            currency: field_4,
            invoice: field_5,
            payment_transaction: field_6,
            status: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TopUp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "charged_amount", &self.charged_amount)?;
        crate::models::codec::put_some(out, "checkout_url", &self.checkout_url)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        crate::models::codec::put_some(out, "payment_transaction", &self.payment_transaction)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TopUp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TopUp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
