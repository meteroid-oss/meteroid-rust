// this file is @generated
use super::{
    credit_applies_to::CreditAppliesTo, credit_grant_id::CreditGrantId,
    credit_grant_source::CreditGrantSource, credit_grant_type::CreditGrantType,
    credit_note_id::CreditNoteId, customer_id::CustomerId, event_id::EventId,
    event_type::EventType, invoice_id::InvoiceId, ledger_entry_id::LedgerEntryId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletFundedEvent {
    /// In minor units of `currency` or `credit_unit`.
    pub amount: i64,

    /// The products whose charges the grant pays; empty when it pays every product.
    pub applicable_product_ids: Vec<String>,

    /// What the grant pays: ALL any charge, USAGE only usage charges.
    pub applies_to: CreditAppliesTo,

    /// The grant the credit entered.
    pub credit_grant_id: CreditGrantId,

    /// The credit note that gave the credit back.
    pub credit_note_id: Option<CreditNoteId>,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when the amounts are in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// PAID or PROMOTIONAL: whether the credit applies after or before tax.
    pub grant_type: CreditGrantType,

    /// The invoice that bought the credit, or whose void gave it back.
    pub invoice_id: Option<InvoiceId>,

    /// The credit ledger entry recording the movement.
    pub ledger_entry_id: LedgerEntryId,

    /// Where the credit came from.
    pub source: CreditGrantSource,

    /// The subscription the grant belongs to: it pays only that subscription's charges. Null when
    /// it pays any of the customer's subscriptions.
    pub subscription_id: Option<String>,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletFundedEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        applicable_product_ids: Vec<String>,
        applies_to: impl Into<CreditAppliesTo>,
        credit_grant_id: impl Into<CreditGrantId>,
        customer_id: impl Into<CustomerId>,
        grant_type: impl Into<CreditGrantType>,
        ledger_entry_id: impl Into<LedgerEntryId>,
        source: impl Into<CreditGrantSource>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            amount,
            applicable_product_ids,
            applies_to: applies_to.into(),
            credit_grant_id: credit_grant_id.into(),
            credit_note_id: None,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            customer_id: customer_id.into(),
            grant_type: grant_type.into(),
            invoice_id: None,
            ledger_entry_id: ledger_entry_id.into(),
            source: source.into(),
            subscription_id: None,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletFundedEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("applicable_product_ids")?;
        let field_2 = fields.required("applies_to")?;
        let field_3 = fields.required("credit_grant_id")?;
        let field_4 = fields.optional("credit_note_id")?;
        let field_5 = fields.optional("credit_unit")?;
        let field_6 = fields.optional("credit_unit_precision")?;
        let field_7 = fields.optional("currency")?;
        let field_8 = fields.required("customer_id")?;
        let field_9 = fields.required("grant_type")?;
        let field_10 = fields.optional("invoice_id")?;
        let field_11 = fields.required("ledger_entry_id")?;
        let field_12 = fields.required("source")?;
        let field_13 = fields.optional("subscription_id")?;
        let field_14 = fields.required("id")?;
        let field_15 = fields.required("timestamp")?;
        let field_16 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applicable_product_ids: field_1,
            applies_to: field_2,
            credit_grant_id: field_3,
            credit_note_id: field_4,
            credit_unit: field_5,
            credit_unit_precision: field_6,
            currency: field_7,
            customer_id: field_8,
            grant_type: field_9,
            invoice_id: field_10,
            ledger_entry_id: field_11,
            source: field_12,
            subscription_id: field_13,
            id: field_14,
            timestamp: field_15,
            r#type: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletFundedEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("applicable_product_ids", &self.applicable_product_ids)?;
        out.put("applies_to", &self.applies_to)?;
        out.put("credit_grant_id", &self.credit_grant_id)?;
        crate::models::codec::put_some(out, "credit_note_id", &self.credit_note_id)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("grant_type", &self.grant_type)?;
        crate::models::codec::put_some(out, "invoice_id", &self.invoice_id)?;
        out.put("ledger_entry_id", &self.ledger_entry_id)?;
        out.put("source", &self.source)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletFundedEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletFundedEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
