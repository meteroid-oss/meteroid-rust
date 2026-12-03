// this file is @generated
use super::{
    credit_note_id::CreditNoteId, credit_note_status::CreditNoteStatus, credit_type::CreditType,
    currency::Currency, customer_id::CustomerId, invoice_id::InvoiceId,
    invoice_line_item::InvoiceLineItem, plan_version_id::PlanVersionId,
    subscription_id::SubscriptionId, tax_breakdown_item::TaxBreakdownItem,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditNote {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub credit_note_number: String,

    pub credit_type: CreditType,

    pub credited_amount_cents: i64,

    pub currency: Currency,

    /// User-defined custom property values, keyed by definition `key`.
    pub custom_properties: serde_json::Value,

    pub customer_id: CustomerId,

    pub finalized_at: Option<chrono::DateTime<chrono::Utc>>,

    pub id: CreditNoteId,

    pub invoice_id: InvoiceId,

    pub invoice_number: String,

    pub line_items: Vec<InvoiceLineItem>,

    pub memo: Option<String>,

    pub plan_version_id: Option<PlanVersionId>,

    pub reason: Option<String>,

    pub refunded_amount_cents: i64,

    pub status: CreditNoteStatus,

    pub subscription_id: Option<SubscriptionId>,

    pub subtotal: i64,

    pub tax_amount: i64,

    pub tax_breakdown: Vec<TaxBreakdownItem>,

    pub total: i64,

    pub updated_at: Option<chrono::DateTime<chrono::Utc>>,

    pub voided_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditNote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        credit_note_number: impl Into<String>,
        credit_type: impl Into<CreditType>,
        credited_amount_cents: i64,
        currency: impl Into<Currency>,
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        id: impl Into<CreditNoteId>,
        invoice_id: impl Into<InvoiceId>,
        invoice_number: impl Into<String>,
        line_items: Vec<InvoiceLineItem>,
        refunded_amount_cents: i64,
        status: impl Into<CreditNoteStatus>,
        subtotal: i64,
        tax_amount: i64,
        tax_breakdown: Vec<TaxBreakdownItem>,
        total: i64,
    ) -> Self {
        Self {
            created_at,
            credit_note_number: credit_note_number.into(),
            credit_type: credit_type.into(),
            credited_amount_cents,
            currency: currency.into(),
            custom_properties,
            customer_id: customer_id.into(),
            finalized_at: None,
            id: id.into(),
            invoice_id: invoice_id.into(),
            invoice_number: invoice_number.into(),
            line_items,
            memo: None,
            plan_version_id: None,
            reason: None,
            refunded_amount_cents,
            status: status.into(),
            subscription_id: None,
            subtotal,
            tax_amount,
            tax_breakdown,
            total,
            updated_at: None,
            voided_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditNote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("credit_note_number")?;
        let field_2 = fields.required("credit_type")?;
        let field_3 = fields.required("credited_amount_cents")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.required("custom_properties")?;
        let field_6 = fields.required("customer_id")?;
        let field_7 = fields.optional("finalized_at")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("invoice_id")?;
        let field_10 = fields.required("invoice_number")?;
        let field_11 = fields.required("line_items")?;
        let field_12 = fields.optional("memo")?;
        let field_13 = fields.optional("plan_version_id")?;
        let field_14 = fields.optional("reason")?;
        let field_15 = fields.required("refunded_amount_cents")?;
        let field_16 = fields.required("status")?;
        let field_17 = fields.optional("subscription_id")?;
        let field_18 = fields.required("subtotal")?;
        let field_19 = fields.required("tax_amount")?;
        let field_20 = fields.required("tax_breakdown")?;
        let field_21 = fields.required("total")?;
        let field_22 = fields.optional("updated_at")?;
        let field_23 = fields.optional("voided_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            credit_note_number: field_1,
            credit_type: field_2,
            credited_amount_cents: field_3,
            currency: field_4,
            custom_properties: field_5,
            customer_id: field_6,
            finalized_at: field_7,
            id: field_8,
            invoice_id: field_9,
            invoice_number: field_10,
            line_items: field_11,
            memo: field_12,
            plan_version_id: field_13,
            reason: field_14,
            refunded_amount_cents: field_15,
            status: field_16,
            subscription_id: field_17,
            subtotal: field_18,
            tax_amount: field_19,
            tax_breakdown: field_20,
            total: field_21,
            updated_at: field_22,
            voided_at: field_23,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditNote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("credit_note_number", &self.credit_note_number)?;
        out.put("credit_type", &self.credit_type)?;
        out.put("credited_amount_cents", &self.credited_amount_cents)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "finalized_at", &self.finalized_at)?;
        out.put("id", &self.id)?;
        out.put("invoice_id", &self.invoice_id)?;
        out.put("invoice_number", &self.invoice_number)?;
        out.put("line_items", &self.line_items)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "plan_version_id", &self.plan_version_id)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("refunded_amount_cents", &self.refunded_amount_cents)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("subtotal", &self.subtotal)?;
        out.put("tax_amount", &self.tax_amount)?;
        out.put("tax_breakdown", &self.tax_breakdown)?;
        out.put("total", &self.total)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "voided_at", &self.voided_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditNote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditNote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
