// this file is @generated
use super::{
    credit_note_id::CreditNoteId, customer_id::CustomerId, invoice_id::InvoiceId,
    payment_transaction_id::PaymentTransactionId,
};

/// Spent credit reported by `wallet.credit_unrecovered` is backed again.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletCreditRecoveredEventData {
    /// Cause of the loss this recovers: `PAYMENT_DISPUTED`, `PAYMENT_REVERSED`,
    /// `PAYMENT_REFUNDED` or `CREDIT_NOTE_REFUNDED`.
    pub cause: String,

    /// The refund credit note behind the loss; absent for a reversed payment.
    pub credit_note_id: Option<CreditNoteId>,

    /// Spent credit an earlier `wallet.credit_unrecovered` reported that is backed again, in
    /// minor units: the money came back, or the credit was returned and taken back.
    pub credit_recovered: i64,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// The loss of this money flow (an invoice's payments, a credit note, or a payment) once
    /// this event applies.
    pub credit_unrecovered_total: i64,

    /// Absent when the amounts are in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// The invoice whose money bought the credit; absent for a payment no invoice took.
    pub invoice_id: Option<InvoiceId>,

    /// The payment whose reinstatement recovered it, if one did; always set when `invoice_id`
    /// is absent.
    pub payment_id: Option<PaymentTransactionId>,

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
        customer_id: impl Into<CustomerId>,
    ) -> Self {
        Self {
            cause: cause.into(),
            credit_note_id: None,
            credit_recovered,
            credit_unit: None,
            credit_unit_precision: None,
            credit_unrecovered_total,
            currency: None,
            customer_id: customer_id.into(),
            invoice_id: None,
            payment_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletCreditRecoveredEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cause")?;
        let field_1 = fields.optional("credit_note_id")?;
        let field_2 = fields.required("credit_recovered")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.optional("credit_unit_precision")?;
        let field_5 = fields.required("credit_unrecovered_total")?;
        let field_6 = fields.optional("currency")?;
        let field_7 = fields.required("customer_id")?;
        let field_8 = fields.optional("invoice_id")?;
        let field_9 = fields.optional("payment_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            cause: field_0,
            credit_note_id: field_1,
            credit_recovered: field_2,
            credit_unit: field_3,
            credit_unit_precision: field_4,
            credit_unrecovered_total: field_5,
            currency: field_6,
            customer_id: field_7,
            invoice_id: field_8,
            payment_id: field_9,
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
        crate::models::codec::put_some(out, "credit_note_id", &self.credit_note_id)?;
        out.put("credit_recovered", &self.credit_recovered)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        out.put("credit_unrecovered_total", &self.credit_unrecovered_total)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "invoice_id", &self.invoice_id)?;
        crate::models::codec::put_some(out, "payment_id", &self.payment_id)?;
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
