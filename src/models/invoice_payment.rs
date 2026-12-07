// this file is @generated
use super::{
    credit_note_ref::CreditNoteRef, payment_state::PaymentState,
    payment_transaction_id::PaymentTransactionId, payment_type::PaymentType,
    reversal_kind::ReversalKind,
};

/// A payment of the invoice, or a refund from one.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoicePayment {
    /// In minor units.
    pub amount: i64,

    /// Of `amount_reversed`, what disputes took, in minor units: the invoice stays paid.
    pub amount_disputed: i64,

    /// Given back voluntarily, in minor units: the invoice stays paid, the refund's credit note
    /// reduces it.
    pub amount_refunded: i64,

    /// Clawed back (chargeback, recall, lost dispute), in minor units.
    pub amount_reversed: i64,

    /// The credit note a refund was drawn against.
    pub credit_note: Option<CreditNoteRef>,

    /// ISO 4217, the invoice's.
    pub currency: String,

    /// Why it failed.
    pub error: Option<String>,

    /// The payment's id: `POST /invoices/{id}/payments/{payment_id}/reverse` names it.
    pub id: PaymentTransactionId,

    /// When the provider processed it, or when a payment recorded by hand was received; absent
    /// while it is not processed.
    pub processed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The provider's id of it, or the reference a payment recorded by hand was given.
    pub reference: Option<String>,

    /// A refund's payment: the payment it gives money back from.
    pub refunds_payment: Option<PaymentTransactionId>,

    /// Why it was clawed back; absent on a payment never reversed.
    pub reversal_kind: Option<ReversalKind>,

    /// The reason given when it was reversed.
    pub reversal_reason: Option<String>,

    /// Where it is.
    pub status: PaymentState,

    /// A payment, or a refund from one.
    pub r#type: PaymentType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoicePayment {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        amount_disputed: i64,
        amount_refunded: i64,
        amount_reversed: i64,
        currency: impl Into<String>,
        id: impl Into<PaymentTransactionId>,
        status: impl Into<PaymentState>,
        r#type: impl Into<PaymentType>,
    ) -> Self {
        Self {
            amount,
            amount_disputed,
            amount_refunded,
            amount_reversed,
            credit_note: None,
            currency: currency.into(),
            error: None,
            id: id.into(),
            processed_at: None,
            reference: None,
            refunds_payment: None,
            reversal_kind: None,
            reversal_reason: None,
            status: status.into(),
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoicePayment {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("amount_disputed")?;
        let field_2 = fields.required("amount_refunded")?;
        let field_3 = fields.required("amount_reversed")?;
        let field_4 = fields.optional("credit_note")?;
        let field_5 = fields.required("currency")?;
        let field_6 = fields.optional("error")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.optional("processed_at")?;
        let field_9 = fields.optional("reference")?;
        let field_10 = fields.optional("refunds_payment")?;
        let field_11 = fields.optional("reversal_kind")?;
        let field_12 = fields.optional("reversal_reason")?;
        let field_13 = fields.required("status")?;
        let field_14 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            amount_disputed: field_1,
            amount_refunded: field_2,
            amount_reversed: field_3,
            credit_note: field_4,
            currency: field_5,
            error: field_6,
            id: field_7,
            processed_at: field_8,
            reference: field_9,
            refunds_payment: field_10,
            reversal_kind: field_11,
            reversal_reason: field_12,
            status: field_13,
            r#type: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoicePayment {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("amount_disputed", &self.amount_disputed)?;
        out.put("amount_refunded", &self.amount_refunded)?;
        out.put("amount_reversed", &self.amount_reversed)?;
        crate::models::codec::put_some(out, "credit_note", &self.credit_note)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "error", &self.error)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "processed_at", &self.processed_at)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::put_some(out, "refunds_payment", &self.refunds_payment)?;
        crate::models::codec::put_some(out, "reversal_kind", &self.reversal_kind)?;
        crate::models::codec::put_some(out, "reversal_reason", &self.reversal_reason)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoicePayment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoicePayment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
