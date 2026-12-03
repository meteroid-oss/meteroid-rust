// this file is @generated
use super::{
    credit_note_id::CreditNoteId, customer_payment_method_id::CustomerPaymentMethodId,
    payment_method_info::PaymentMethodInfo, payment_status_enum::PaymentStatusEnum,
    payment_transaction_id::PaymentTransactionId, payment_type_enum::PaymentTypeEnum,
    refund_mode::RefundMode, reversal_kind::ReversalKind,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Transaction {
    pub amount: i64,

    /// On a PAYMENT: the part of `amount_reversed` lost to disputes or chargebacks. The invoice
    /// stays paid; only the rest of `amount_reversed` (a failed collection) reopens it.
    pub amount_disputed: Option<i64>,

    /// On a PAYMENT: how much was voluntarily given back (the sum of its settled REFUND
    /// children). The invoice stays paid — the Refund credit note is what reduces it.
    pub amount_refunded: i64,

    /// On a PAYMENT: how much was involuntarily clawed back (chargeback, bank recall, lost
    /// dispute). This is what the invoice nets out, reopening it.
    pub amount_reversed: i64,

    /// On a PAYMENT: what the provider withdrew above what the payment still held (refunded
    /// before). Never applied to the invoice or credit: contest it with the provider.
    pub amount_reversed_excess: Option<i64>,

    /// Set on a REFUND drawn against a finalized Refund credit note.
    pub credit_note_id: Option<CreditNoteId>,

    pub currency: String,

    pub error: Option<String>,

    pub id: PaymentTransactionId,

    /// Set on a REFUND: the settled payment the money is given back from.
    pub parent_transaction_id: Option<PaymentTransactionId>,

    pub payment_method_id: Option<CustomerPaymentMethodId>,

    pub payment_method_info: Option<PaymentMethodInfo>,

    pub payment_type: PaymentTypeEnum,

    pub processed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub provider_transaction_id: Option<String>,

    pub refund_mode: Option<RefundMode>,

    pub reversal_kind: Option<ReversalKind>,

    /// The provider's raw cause, or what the operator typed when reversing by hand.
    pub reversal_reason: Option<String>,

    pub status: PaymentStatusEnum,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Transaction {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        amount_refunded: i64,
        amount_reversed: i64,
        currency: impl Into<String>,
        id: impl Into<PaymentTransactionId>,
        payment_type: impl Into<PaymentTypeEnum>,
        status: impl Into<PaymentStatusEnum>,
    ) -> Self {
        Self {
            amount,
            amount_disputed: None,
            amount_refunded,
            amount_reversed,
            amount_reversed_excess: None,
            credit_note_id: None,
            currency: currency.into(),
            error: None,
            id: id.into(),
            parent_transaction_id: None,
            payment_method_id: None,
            payment_method_info: None,
            payment_type: payment_type.into(),
            processed_at: None,
            provider_transaction_id: None,
            refund_mode: None,
            reversal_kind: None,
            reversal_reason: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Transaction {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("amount_disputed")?;
        let field_2 = fields.required("amount_refunded")?;
        let field_3 = fields.required("amount_reversed")?;
        let field_4 = fields.optional("amount_reversed_excess")?;
        let field_5 = fields.optional("credit_note_id")?;
        let field_6 = fields.required("currency")?;
        let field_7 = fields.optional("error")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.optional("parent_transaction_id")?;
        let field_10 = fields.optional("payment_method_id")?;
        let field_11 = fields.optional("payment_method_info")?;
        let field_12 = fields.required("payment_type")?;
        let field_13 = fields.optional("processed_at")?;
        let field_14 = fields.optional("provider_transaction_id")?;
        let field_15 = fields.optional("refund_mode")?;
        let field_16 = fields.optional("reversal_kind")?;
        let field_17 = fields.optional("reversal_reason")?;
        let field_18 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            amount_disputed: field_1,
            amount_refunded: field_2,
            amount_reversed: field_3,
            amount_reversed_excess: field_4,
            credit_note_id: field_5,
            currency: field_6,
            error: field_7,
            id: field_8,
            parent_transaction_id: field_9,
            payment_method_id: field_10,
            payment_method_info: field_11,
            payment_type: field_12,
            processed_at: field_13,
            provider_transaction_id: field_14,
            refund_mode: field_15,
            reversal_kind: field_16,
            reversal_reason: field_17,
            status: field_18,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Transaction {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "amount_disputed", &self.amount_disputed)?;
        out.put("amount_refunded", &self.amount_refunded)?;
        out.put("amount_reversed", &self.amount_reversed)?;
        crate::models::codec::put_some(
            out,
            "amount_reversed_excess",
            &self.amount_reversed_excess,
        )?;
        crate::models::codec::put_some(out, "credit_note_id", &self.credit_note_id)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "error", &self.error)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "parent_transaction_id", &self.parent_transaction_id)?;
        crate::models::codec::put_some(out, "payment_method_id", &self.payment_method_id)?;
        crate::models::codec::put_some(out, "payment_method_info", &self.payment_method_info)?;
        out.put("payment_type", &self.payment_type)?;
        crate::models::codec::put_some(out, "processed_at", &self.processed_at)?;
        crate::models::codec::put_some(
            out,
            "provider_transaction_id",
            &self.provider_transaction_id,
        )?;
        crate::models::codec::put_some(out, "refund_mode", &self.refund_mode)?;
        crate::models::codec::put_some(out, "reversal_kind", &self.reversal_kind)?;
        crate::models::codec::put_some(out, "reversal_reason", &self.reversal_reason)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Transaction {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Transaction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
