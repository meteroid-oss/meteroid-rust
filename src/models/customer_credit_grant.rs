// this file is @generated
use super::{
    applies_to::AppliesTo, credit_grant_id::CreditGrantId, credit_note_ref::CreditNoteRef,
    credit_unit_ref::CreditUnitRef, grant_kind::GrantKind, grant_source::GrantSource,
    grant_status::GrantStatus, grant_type::GrantType, invoice_ref::InvoiceRef, money::Money,
    product_ref::ProductRef, subscription_ref::SubscriptionRef,
};

/// A lot of credit given to or bought by the customer.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerCreditGrant {
    /// Credit granted, in minor units of `currency` or `credit_unit`.
    pub amount: i64,

    /// What the credit pays, combined with `products`.
    pub applies_to: AppliesTo,

    /// On the response that created paid credit costing less than its amount: the promotional
    /// grant made beside it for the difference.
    pub bonus_grant: Option<CreditGrantId>,

    /// What the whole grant was paid, net of tax.
    pub cost: Option<Money>,

    /// `cost` per one credit, in major units of its currency (`"0.008"`).
    pub cost_basis: Option<rust_decimal::Decimal>,

    /// When the grant was recorded.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The credit note that gave the credit back.
    pub credit_note: Option<CreditNoteRef>,

    /// The credit unit its amounts are in; absent for a currency.
    pub credit_unit: Option<CreditUnitRef>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// The currency of its amounts (ISO 4217); absent for a credit unit grant.
    pub currency: Option<String>,

    /// When the credit became, or becomes, spendable.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// When the subscription it belongs to ended: unspent credit lapses then, even before
    /// `expires_at`.
    pub ended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Lost to expiry; present only on an expired grant.
    pub expired_amount: Option<i64>,

    /// When unspent credit lapses; absent when it never does.
    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The grant's id.
    pub id: CreditGrantId,

    /// The invoice that sold the credit, or whose void or negative total gave it back.
    pub invoice: Option<InvoiceRef>,

    /// The group the grant is shown in.
    pub kind: GrantKind,

    /// The group's name as shown: "Included with Pro", "Purchased credit"…
    pub kind_label: String,

    /// Lower is drawn first among grants paying the same charges.
    pub priority: i32,

    /// The products whose charges it pays; empty for every product.
    pub products: Vec<ProductRef>,

    /// Shown on the credit ledger.
    pub reason: String,

    /// Your own reference, e.g. a contract or support ticket.
    pub reference: Option<String>,

    /// Not spent yet, in the same minor units.
    pub remaining: i64,

    /// Where the credit came from.
    pub source: GrantSource,

    /// Where the grant is.
    pub status: GrantStatus,

    /// The subscription it belongs to: it pays that subscription's charges only.
    pub subscription: Option<SubscriptionRef>,

    /// Whether it applies after tax (`paid`) or before (`promotional`).
    pub r#type: GrantType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerCreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        applies_to: impl Into<AppliesTo>,
        created_at: chrono::DateTime<chrono::Utc>,
        effective_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<CreditGrantId>,
        kind: impl Into<GrantKind>,
        kind_label: impl Into<String>,
        priority: i32,
        products: Vec<ProductRef>,
        reason: impl Into<String>,
        remaining: i64,
        source: impl Into<GrantSource>,
        status: impl Into<GrantStatus>,
        r#type: impl Into<GrantType>,
    ) -> Self {
        Self {
            amount,
            applies_to: applies_to.into(),
            bonus_grant: None,
            cost: None,
            cost_basis: None,
            created_at,
            credit_note: None,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            effective_at,
            ended_at: None,
            expired_amount: None,
            expires_at: None,
            id: id.into(),
            invoice: None,
            kind: kind.into(),
            kind_label: kind_label.into(),
            priority,
            products,
            reason: reason.into(),
            reference: None,
            remaining,
            source: source.into(),
            status: status.into(),
            subscription: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerCreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("applies_to")?;
        let field_2 = fields.optional("bonus_grant")?;
        let field_3 = fields.optional("cost")?;
        let field_4 = fields.optional("cost_basis")?;
        let field_5 = fields.required("created_at")?;
        let field_6 = fields.optional("credit_note")?;
        let field_7 = fields.optional("credit_unit")?;
        let field_8 = fields.optional("credit_unit_precision")?;
        let field_9 = fields.optional("currency")?;
        let field_10 = fields.required("effective_at")?;
        let field_11 = fields.optional("ended_at")?;
        let field_12 = fields.optional("expired_amount")?;
        let field_13 = fields.optional("expires_at")?;
        let field_14 = fields.required("id")?;
        let field_15 = fields.optional("invoice")?;
        let field_16 = fields.required("kind")?;
        let field_17 = fields.required("kind_label")?;
        let field_18 = fields.required("priority")?;
        let field_19 = fields.required("products")?;
        let field_20 = fields.required("reason")?;
        let field_21 = fields.optional("reference")?;
        let field_22 = fields.required("remaining")?;
        let field_23 = fields.required("source")?;
        let field_24 = fields.required("status")?;
        let field_25 = fields.optional("subscription")?;
        let field_26 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applies_to: field_1,
            bonus_grant: field_2,
            cost: field_3,
            cost_basis: field_4,
            created_at: field_5,
            credit_note: field_6,
            credit_unit: field_7,
            credit_unit_precision: field_8,
            currency: field_9,
            effective_at: field_10,
            ended_at: field_11,
            expired_amount: field_12,
            expires_at: field_13,
            id: field_14,
            invoice: field_15,
            kind: field_16,
            kind_label: field_17,
            priority: field_18,
            products: field_19,
            reason: field_20,
            reference: field_21,
            remaining: field_22,
            source: field_23,
            status: field_24,
            subscription: field_25,
            r#type: field_26,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerCreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("applies_to", &self.applies_to)?;
        crate::models::codec::put_some(out, "bonus_grant", &self.bonus_grant)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        crate::models::codec::put_some(out, "cost_basis", &self.cost_basis)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "credit_note", &self.credit_note)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("effective_at", &self.effective_at)?;
        crate::models::codec::put_some(out, "ended_at", &self.ended_at)?;
        crate::models::codec::put_some(out, "expired_amount", &self.expired_amount)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "invoice", &self.invoice)?;
        out.put("kind", &self.kind)?;
        out.put("kind_label", &self.kind_label)?;
        out.put("priority", &self.priority)?;
        out.put("products", &self.products)?;
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("remaining", &self.remaining)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerCreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerCreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
