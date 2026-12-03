// this file is @generated
use super::{
    credit_note_id::CreditNoteId, customer_id::CustomerId, event_id::EventId,
    event_type::EventType, invoice_id::InvoiceId, payment_transaction_id::PaymentTransactionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletCreditUnrecoveredEvent {
    /// `PAYMENT_DISPUTED` (lost to a dispute or chargeback), `PAYMENT_REVERSED` (a failed
    /// collection clawed back), `PAYMENT_REFUNDED` (a payment refunded without a credit note, at
    /// the provider or as an overpayment, after the credit it backed was spent) or
    /// `CREDIT_NOTE_REFUNDED`.
    pub cause: String,

    /// The refund credit note that caused the loss; absent for a reversed payment.
    pub credit_note_id: Option<CreditNoteId>,

    /// Unspent credit taken back from the wallet at the same time, in minor units.
    pub credit_taken_back: i64,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Spent credit this event adds to the loss, in minor units. A failed collection reopens its
    /// invoice, which collects it again; a dispute's loss stays unless the dispute is won.
    /// `wallet.credit_recovered` reports what comes back.
    pub credit_unrecovered: i64,

    /// The loss of this money flow (an invoice's payments, a credit note, or a payment) once
    /// this event applies.
    pub credit_unrecovered_total: i64,

    /// Absent when the amounts are in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// The invoice whose money bought the credit; absent for a payment no invoice took (a
    /// plan-change payment kept as credit).
    pub invoice_id: Option<InvoiceId>,

    /// The payment whose reversal or reinstatement moved the loss; always set when `invoice_id`
    /// is absent.
    pub payment_id: Option<PaymentTransactionId>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletCreditUnrecoveredEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cause: impl Into<String>,
        credit_taken_back: i64,
        credit_unrecovered: i64,
        credit_unrecovered_total: i64,
        customer_id: impl Into<CustomerId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            cause: cause.into(),
            credit_note_id: None,
            credit_taken_back,
            credit_unit: None,
            credit_unit_precision: None,
            credit_unrecovered,
            credit_unrecovered_total,
            currency: None,
            customer_id: customer_id.into(),
            invoice_id: None,
            payment_id: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletCreditUnrecoveredEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cause")?;
        let field_1 = fields.optional("credit_note_id")?;
        let field_2 = fields.required("credit_taken_back")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.optional("credit_unit_precision")?;
        let field_5 = fields.required("credit_unrecovered")?;
        let field_6 = fields.required("credit_unrecovered_total")?;
        let field_7 = fields.optional("currency")?;
        let field_8 = fields.required("customer_id")?;
        let field_9 = fields.optional("invoice_id")?;
        let field_10 = fields.optional("payment_id")?;
        let field_11 = fields.required("id")?;
        let field_12 = fields.required("timestamp")?;
        let field_13 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            cause: field_0,
            credit_note_id: field_1,
            credit_taken_back: field_2,
            credit_unit: field_3,
            credit_unit_precision: field_4,
            credit_unrecovered: field_5,
            credit_unrecovered_total: field_6,
            currency: field_7,
            customer_id: field_8,
            invoice_id: field_9,
            payment_id: field_10,
            id: field_11,
            timestamp: field_12,
            r#type: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletCreditUnrecoveredEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cause", &self.cause)?;
        crate::models::codec::put_some(out, "credit_note_id", &self.credit_note_id)?;
        out.put("credit_taken_back", &self.credit_taken_back)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        out.put("credit_unrecovered", &self.credit_unrecovered)?;
        out.put("credit_unrecovered_total", &self.credit_unrecovered_total)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "invoice_id", &self.invoice_id)?;
        crate::models::codec::put_some(out, "payment_id", &self.payment_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletCreditUnrecoveredEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletCreditUnrecoveredEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
