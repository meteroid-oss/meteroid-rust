// this file is @generated
use super::{
    credit_applies_to::CreditAppliesTo, credit_cost::CreditCost, currency::Currency,
    ledger_entry_type::LedgerEntryType,
};

/// One movement of a customer's credit.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LedgerEntry {
    /// Signed change to the credit on account, in minor units.
    pub amount: i64,

    /// What the moved credit's grant pays: ALL any charge, USAGE only usage charges.
    pub applies_to: CreditAppliesTo,

    /// The credit on account after this entry, whatever it applies to.
    pub balance_after: i64,

    /// The share of its grant's cost this entry moved, signed like `amount`: for credit applied
    /// to an invoice it is recognized revenue, for expired credit breakage, for a reversal a
    /// refund. Absent when the grant has no cost.
    pub cost: Option<CreditCost>,

    /// The grant the credit moved in or out of.
    pub credit_grant_id: String,

    /// The credit note that gave the credit back or took it back.
    pub credit_note_id: Option<String>,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent in a credit unit ledger.
    pub currency: Option<Currency>,

    /// When the movement took effect; the ledger is ordered by it.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// The entry's id (`wle_…`).
    pub id: String,

    /// The invoice the credit was applied to, bought on, or given back by.
    pub invoice_id: Option<String>,

    /// Why the credit moved, as shown on the ledger.
    pub reason: String,

    /// When the movement was recorded.
    pub recorded_at: chrono::DateTime<chrono::Utc>,

    /// Your own reference, e.g. a contract or support ticket.
    pub reference: Option<String>,

    /// Position within the currency's ledger in the order the movements took effect, from 1. A
    /// movement recorded later with an earlier date shifts the positions after it: identify an
    /// entry by its `id`.
    pub sequence: i64,

    /// The subscription the moved credit's grant belongs to; null when it pays any of the
    /// customer's subscriptions.
    pub subscription_id: Option<String>,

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
        applies_to: impl Into<CreditAppliesTo>,
        balance_after: i64,
        credit_grant_id: impl Into<String>,
        effective_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<String>,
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
            credit_grant_id: credit_grant_id.into(),
            credit_note_id: None,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            effective_at,
            id: id.into(),
            invoice_id: None,
            reason: reason.into(),
            recorded_at,
            reference: None,
            sequence,
            subscription_id: None,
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
        let field_4 = fields.required("credit_grant_id")?;
        let field_5 = fields.optional("credit_note_id")?;
        let field_6 = fields.optional("credit_unit")?;
        let field_7 = fields.optional("credit_unit_precision")?;
        let field_8 = fields.optional("currency")?;
        let field_9 = fields.required("effective_at")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.optional("invoice_id")?;
        let field_12 = fields.required("reason")?;
        let field_13 = fields.required("recorded_at")?;
        let field_14 = fields.optional("reference")?;
        let field_15 = fields.required("sequence")?;
        let field_16 = fields.optional("subscription_id")?;
        let field_17 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applies_to: field_1,
            balance_after: field_2,
            cost: field_3,
            credit_grant_id: field_4,
            credit_note_id: field_5,
            credit_unit: field_6,
            credit_unit_precision: field_7,
            currency: field_8,
            effective_at: field_9,
            id: field_10,
            invoice_id: field_11,
            reason: field_12,
            recorded_at: field_13,
            reference: field_14,
            sequence: field_15,
            subscription_id: field_16,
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
        out.put("credit_grant_id", &self.credit_grant_id)?;
        out.put("credit_note_id", &self.credit_note_id)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("effective_at", &self.effective_at)?;
        out.put("id", &self.id)?;
        out.put("invoice_id", &self.invoice_id)?;
        out.put("reason", &self.reason)?;
        out.put("recorded_at", &self.recorded_at)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("sequence", &self.sequence)?;
        out.put("subscription_id", &self.subscription_id)?;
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
