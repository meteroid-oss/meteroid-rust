// this file is @generated
use super::{
    credit_note_id::CreditNoteId, decline_kind::DeclineKind, event_id::EventId,
    event_type::EventType, invoice_id::InvoiceId, payment_status_enum::PaymentStatusEnum,
    payment_transaction_id::PaymentTransactionId, payment_type_enum::PaymentTypeEnum,
    refund_mode::RefundMode, reversal_kind::ReversalKind,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaymentEvent {
    pub amount: i64,

    /// The part of `amount_reversed` lost to disputes or chargebacks: the invoice stays paid.
    pub amount_disputed: Option<i64>,

    pub amount_refunded: i64,

    pub amount_reversed: i64,

    /// What the provider withdrew above what the payment still held (refunded before); never
    /// applied to the invoice or credit. Contest it with the provider.
    pub amount_reversed_excess: Option<i64>,

    pub credit_note_id: Option<CreditNoteId>,

    pub currency: String,

    pub decline_kind: Option<DeclineKind>,

    pub error: Option<String>,

    pub invoice_id: Option<InvoiceId>,

    pub parent_transaction_id: Option<PaymentTransactionId>,

    pub payment_type: PaymentTypeEnum,

    pub processed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub provider_transaction_id: Option<String>,

    pub refund_mode: Option<RefundMode>,

    pub reversal_kind: Option<ReversalKind>,

    pub status: PaymentStatusEnum,

    pub transaction_id: PaymentTransactionId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        amount_refunded: i64,
        amount_reversed: i64,
        currency: impl Into<String>,
        payment_type: impl Into<PaymentTypeEnum>,
        status: impl Into<PaymentStatusEnum>,
        transaction_id: impl Into<PaymentTransactionId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            amount,
            amount_disputed: None,
            amount_refunded,
            amount_reversed,
            amount_reversed_excess: None,
            credit_note_id: None,
            currency: currency.into(),
            decline_kind: None,
            error: None,
            invoice_id: None,
            parent_transaction_id: None,
            payment_type: payment_type.into(),
            processed_at: None,
            provider_transaction_id: None,
            refund_mode: None,
            reversal_kind: None,
            status: status.into(),
            transaction_id: transaction_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("amount_disputed")?;
        let field_2 = fields.required("amount_refunded")?;
        let field_3 = fields.required("amount_reversed")?;
        let field_4 = fields.optional("amount_reversed_excess")?;
        let field_5 = fields.optional("credit_note_id")?;
        let field_6 = fields.required("currency")?;
        let field_7 = fields.optional("decline_kind")?;
        let field_8 = fields.optional("error")?;
        let field_9 = fields.optional("invoice_id")?;
        let field_10 = fields.optional("parent_transaction_id")?;
        let field_11 = fields.required("payment_type")?;
        let field_12 = fields.optional("processed_at")?;
        let field_13 = fields.optional("provider_transaction_id")?;
        let field_14 = fields.optional("refund_mode")?;
        let field_15 = fields.optional("reversal_kind")?;
        let field_16 = fields.required("status")?;
        let field_17 = fields.required("transaction_id")?;
        let field_18 = fields.required("id")?;
        let field_19 = fields.required("timestamp")?;
        let field_20 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            amount_disputed: field_1,
            amount_refunded: field_2,
            amount_reversed: field_3,
            amount_reversed_excess: field_4,
            credit_note_id: field_5,
            currency: field_6,
            decline_kind: field_7,
            error: field_8,
            invoice_id: field_9,
            parent_transaction_id: field_10,
            payment_type: field_11,
            processed_at: field_12,
            provider_transaction_id: field_13,
            refund_mode: field_14,
            reversal_kind: field_15,
            status: field_16,
            transaction_id: field_17,
            id: field_18,
            timestamp: field_19,
            r#type: field_20,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentEvent {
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
        crate::models::codec::put_some(out, "decline_kind", &self.decline_kind)?;
        crate::models::codec::put_some(out, "error", &self.error)?;
        crate::models::codec::put_some(out, "invoice_id", &self.invoice_id)?;
        crate::models::codec::put_some(out, "parent_transaction_id", &self.parent_transaction_id)?;
        out.put("payment_type", &self.payment_type)?;
        crate::models::codec::put_some(out, "processed_at", &self.processed_at)?;
        crate::models::codec::put_some(
            out,
            "provider_transaction_id",
            &self.provider_transaction_id,
        )?;
        crate::models::codec::put_some(out, "refund_mode", &self.refund_mode)?;
        crate::models::codec::put_some(out, "reversal_kind", &self.reversal_kind)?;
        out.put("status", &self.status)?;
        out.put("transaction_id", &self.transaction_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
