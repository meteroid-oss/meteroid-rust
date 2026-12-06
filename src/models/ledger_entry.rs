// this file is @generated
use super::{
    applies_to::AppliesTo, credit_grant_id::CreditGrantId, credit_note_ref::CreditNoteRef,
    credit_unit_ref::CreditUnitRef, invoice_ref::InvoiceRef, ledger_entry_id::LedgerEntryId,
    ledger_entry_type::LedgerEntryType, money::Money, subscription_ref::SubscriptionRef,
};

/// One movement of the customer's credit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LedgerEntry {
    /// Signed change of the credit on account.
    pub amount: i64,

    /// What the grant's credit pays.
    pub applies_to: AppliesTo,

    /// The credit on account after it.
    pub balance_after: i64,

    /// The share of its grant's cost it moved, signed like `amount`.
    pub cost: Option<Money>,

    /// The credit note that gave the credit back or removed it.
    pub credit_note: Option<CreditNoteRef>,

    /// The credit unit its amounts are in; absent for a currency.
    pub credit_unit: Option<CreditUnitRef>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// The currency of its amounts (ISO 4217); absent for a credit unit ledger.
    pub currency: Option<String>,

    /// When the movement took effect: the ledger's order.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// The grant the credit moved in or out of.
    pub grant: CreditGrantId,

    /// The movement's id.
    pub id: LedgerEntryId,

    /// The invoice the credit was applied to or given back by.
    pub invoice: Option<InvoiceRef>,

    /// Why the credit moved, as the ledger shows it.
    pub reason: String,

    /// When it was recorded.
    pub recorded_at: chrono::DateTime<chrono::Utc>,

    /// Your own reference, e.g. a contract or support ticket.
    pub reference: Option<String>,

    /// Position in the wallet's ledger, from 1, in the order movements took effect.
    pub sequence: i64,

    /// The subscription the grant belongs to, when it belongs to one.
    pub subscription: Option<SubscriptionRef>,

    /// What moved the credit.
    pub r#type: LedgerEntryType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LedgerEntry {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        applies_to: impl Into<AppliesTo>,
        balance_after: i64,
        effective_at: chrono::DateTime<chrono::Utc>,
        grant: impl Into<CreditGrantId>,
        id: impl Into<LedgerEntryId>,
        reason: impl Into<String>,
        recorded_at: chrono::DateTime<chrono::Utc>,
        sequence: i64,
        r#type: impl Into<LedgerEntryType>,
    ) -> Self {
        Self {
            amount,
            applies_to: applies_to.into(),
            balance_after,
            cost: None,
            credit_note: None,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            effective_at,
            grant: grant.into(),
            id: id.into(),
            invoice: None,
            reason: reason.into(),
            recorded_at,
            reference: None,
            sequence,
            subscription: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LedgerEntry {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("applies_to")?;
        let field_2 = fields.required("balance_after")?;
        let field_3 = fields.optional("cost")?;
        let field_4 = fields.optional("credit_note")?;
        let field_5 = fields.optional("credit_unit")?;
        let field_6 = fields.optional("credit_unit_precision")?;
        let field_7 = fields.optional("currency")?;
        let field_8 = fields.required("effective_at")?;
        let field_9 = fields.required("grant")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.optional("invoice")?;
        let field_12 = fields.required("reason")?;
        let field_13 = fields.required("recorded_at")?;
        let field_14 = fields.optional("reference")?;
        let field_15 = fields.required("sequence")?;
        let field_16 = fields.optional("subscription")?;
        let field_17 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applies_to: field_1,
            balance_after: field_2,
            cost: field_3,
            credit_note: field_4,
            credit_unit: field_5,
            credit_unit_precision: field_6,
            currency: field_7,
            effective_at: field_8,
            grant: field_9,
            id: field_10,
            invoice: field_11,
            reason: field_12,
            recorded_at: field_13,
            reference: field_14,
            sequence: field_15,
            subscription: field_16,
            r#type: field_17,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LedgerEntry {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("applies_to", &self.applies_to)?;
        out.put("balance_after", &self.balance_after)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        crate::models::codec::put_some(out, "credit_note", &self.credit_note)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("effective_at", &self.effective_at)?;
        out.put("grant", &self.grant)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        out.put("reason", &self.reason)?;
        out.put("recorded_at", &self.recorded_at)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("sequence", &self.sequence)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LedgerEntry {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LedgerEntry {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
