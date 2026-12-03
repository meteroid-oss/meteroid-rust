// this file is @generated
use super::{
    credit_applies_to::CreditAppliesTo, credit_cost::CreditCost,
    credit_grant_kind::CreditGrantKind, credit_grant_source::CreditGrantSource,
    credit_grant_status::CreditGrantStatus, credit_grant_type::CreditGrantType, currency::Currency,
    product_id::ProductId,
};

/// A lot of credit given to or bought by a customer. An invoice applies promotional currency
/// credit before tax and paid credit after it. Within each, it draws the grants that belong to
/// the invoiced subscription first, then grants restricted to products (the fewest products
/// first), then usage-only grants, then the others; then by lowest `priority`, then the soonest
/// to lapse.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditGrant {
    /// Amount granted, in minor units of `currency` or `credit_unit`.
    pub amount: i64,

    /// The products whose charges the credit pays, combined with `applies_to`; empty when it
    /// applies to every product.
    pub applicable_product_ids: Vec<ProductId>,

    /// ALL pays any charge on an invoice; USAGE only usage charges.
    pub applies_to: CreditAppliesTo,

    /// Only on the response that created a PAID currency grant whose `cost` was below its
    /// amount: the PROMOTIONAL "Bonus credit" grant created beside it for the difference, with
    /// the same expiry, scope and priority.
    pub bonus_grant_id: Option<String>,

    /// What the whole grant was paid, net of tax: zero for promotional or included credit. A
    /// PAID grant created through the API without an invoice ("Paid outside Meteroid") carries
    /// the cost it was given. Absent for credit granted before costs were recorded.
    pub cost: Option<CreditCost>,

    /// `cost` per one major unit of credit, in major units of the cost currency (e.g. "0.008"),
    /// rounded to 12 decimal places, for display only.
    pub cost_basis: Option<String>,

    /// When the grant was recorded.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The credit note that gave the credit back.
    pub credit_note_id: Option<String>,

    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when the grant is in a credit unit.
    pub currency: Option<Currency>,

    /// When the credit became spendable.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// When the subscription the grant belongs to ended, if it ended. Unspent credit lapses then
    /// (status EXPIRED), even before `expires_at`.
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Lost to expiry; present only on an expired grant.
    pub expired_amount: Option<i64>,

    /// When unspent credit lapses; absent never expires.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The grant's id (`cgr_…`).
    pub id: String,

    /// The invoice that sold the credit, or whose void or negative total gave it back.
    pub invoice_id: Option<String>,

    /// The group the grant is shown in: INCLUDED, PREPAID, BONUS or ACCOUNT_BALANCE.
    pub kind: CreditGrantKind,

    /// The group's name as Meteroid shows it: "Included with <plan>", "Purchased credit", "Free
    /// credit" or "Account balance".
    pub kind_label: String,

    /// Lower values are drawn first among grants of the same type that pay the same charges; 100
    /// by default.
    pub priority: i32,

    /// Shown on the credit ledger.
    pub reason: String,

    /// Your own reference, e.g. a contract or support ticket.
    pub reference: Option<String>,

    /// Not spent yet, in the same minor units.
    pub remaining: i64,

    /// Where the credit came from.
    pub source: CreditGrantSource,

    /// PENDING until `effective_at`, then ACTIVE, DEPLETED once spent, or EXPIRED.
    pub status: CreditGrantStatus,

    /// The subscription the grant belongs to (`sub_…`): it pays only that subscription's
    /// charges, and lapses when the subscription ends. Null when it pays any of the customer's
    /// subscriptions.
    pub subscription_id: Option<String>,

    /// PAID or PROMOTIONAL: whether it applies after or before tax.
    pub r#type: CreditGrantType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        applicable_product_ids: Vec<ProductId>,
        applies_to: impl Into<CreditAppliesTo>,
        created_at: chrono::DateTime<chrono::Utc>,
        effective_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<String>,
        kind: impl Into<CreditGrantKind>,
        kind_label: impl Into<String>,
        priority: i32,
        reason: impl Into<String>,
        remaining: i64,
        source: impl Into<CreditGrantSource>,
        status: impl Into<CreditGrantStatus>,
        r#type: impl Into<CreditGrantType>,
    ) -> Self {
        Self {
            amount,
            applicable_product_ids,
            applies_to: applies_to.into(),
            bonus_grant_id: None,
            cost: None,
            cost_basis: None,
            created_at,
            credit_note_id: None,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            effective_at,
            ended_at: None,
            expired_amount: None,
            expires_at: None,
            id: id.into(),
            invoice_id: None,
            kind: kind.into(),
            kind_label: kind_label.into(),
            priority,
            reason: reason.into(),
            reference: None,
            remaining,
            source: source.into(),
            status: status.into(),
            subscription_id: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("applicable_product_ids")?;
        let field_2 = fields.required("applies_to")?;
        let field_3 = fields.optional("bonus_grant_id")?;
        let field_4 = fields.optional("cost")?;
        let field_5 = fields.optional("cost_basis")?;
        let field_6 = fields.required("created_at")?;
        let field_7 = fields.optional("credit_note_id")?;
        let field_8 = fields.optional("credit_unit")?;
        let field_9 = fields.optional("credit_unit_precision")?;
        let field_10 = fields.optional("currency")?;
        let field_11 = fields.required("effective_at")?;
        let field_12 = fields.optional("ended_at")?;
        let field_13 = fields.optional("expired_amount")?;
        let field_14 = fields.optional("expires_at")?;
        let field_15 = fields.required("id")?;
        let field_16 = fields.optional("invoice_id")?;
        let field_17 = fields.required("kind")?;
        let field_18 = fields.required("kind_label")?;
        let field_19 = fields.required("priority")?;
        let field_20 = fields.required("reason")?;
        let field_21 = fields.optional("reference")?;
        let field_22 = fields.required("remaining")?;
        let field_23 = fields.required("source")?;
        let field_24 = fields.required("status")?;
        let field_25 = fields.optional("subscription_id")?;
        let field_26 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applicable_product_ids: field_1,
            applies_to: field_2,
            bonus_grant_id: field_3,
            cost: field_4,
            cost_basis: field_5,
            created_at: field_6,
            credit_note_id: field_7,
            credit_unit: field_8,
            credit_unit_precision: field_9,
            currency: field_10,
            effective_at: field_11,
            ended_at: field_12,
            expired_amount: field_13,
            expires_at: field_14,
            id: field_15,
            invoice_id: field_16,
            kind: field_17,
            kind_label: field_18,
            priority: field_19,
            reason: field_20,
            reference: field_21,
            remaining: field_22,
            source: field_23,
            status: field_24,
            subscription_id: field_25,
            r#type: field_26,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("applicable_product_ids", &self.applicable_product_ids)?;
        out.put("applies_to", &self.applies_to)?;
        crate::models::codec::put_some(out, "bonus_grant_id", &self.bonus_grant_id)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        crate::models::codec::put_some(out, "cost_basis", &self.cost_basis)?;
        out.put("created_at", &self.created_at)?;
        out.put("credit_note_id", &self.credit_note_id)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("effective_at", &self.effective_at)?;
        crate::models::codec::put_some(out, "ended_at", &self.ended_at)?;
        crate::models::codec::put_some(out, "expired_amount", &self.expired_amount)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        out.put("invoice_id", &self.invoice_id)?;
        out.put("kind", &self.kind)?;
        out.put("kind_label", &self.kind_label)?;
        out.put("priority", &self.priority)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("remaining", &self.remaining)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        out.put("subscription_id", &self.subscription_id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
