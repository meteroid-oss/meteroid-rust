// this file is @generated
use super::{
    invoice_line_credit_unit::InvoiceLineCreditUnit,
    invoice_line_usage_breakdown::InvoiceLineUsageBreakdown, sub_line_item::SubLineItem,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceLineItem {
    pub amount_total: i64,

    /// Usage priced in a credit unit. The line's money amounts then only carry the credits the
    /// customer's balance in that unit did not cover, billed at `rate`.
    pub credit_unit: Option<InvoiceLineCreditUnit>,

    pub description: Option<String>,

    pub end_date: chrono::NaiveDate,

    pub name: String,

    /// Absent on a line whose sub-lines carry its quantities.
    pub quantity: Option<rust_decimal::Decimal>,

    /// The tax-included unit price the customer was quoted, on a line billed from
    /// tax-inclusive prices. `unit_price` is its net counterpart.
    pub quoted_unit_price: Option<rust_decimal::Decimal>,

    pub start_date: chrono::NaiveDate,

    pub sub_line_items: Vec<SubLineItem>,

    pub tax_rate: rust_decimal::Decimal,

    /// Absent on a line whose sub-lines carry its prices.
    pub unit_price: Option<rust_decimal::Decimal>,

    /// The line broken down by its metric's `usage_breakdown_key`: each value's quantity and its
    /// part of the line's amount. Together they add up to the line's quantity and amount.
    pub usage_breakdown: Option<InvoiceLineUsageBreakdown>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceLineItem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_total: i64,
        end_date: chrono::NaiveDate,
        name: impl Into<String>,
        start_date: chrono::NaiveDate,
        sub_line_items: Vec<SubLineItem>,
        tax_rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            amount_total,
            credit_unit: None,
            description: None,
            end_date,
            name: name.into(),
            quantity: None,
            quoted_unit_price: None,
            start_date,
            sub_line_items,
            tax_rate,
            unit_price: None,
            usage_breakdown: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceLineItem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_total")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("description")?;
        let field_3 = fields.required("end_date")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("quantity")?;
        let field_6 = fields.optional("quoted_unit_price")?;
        let field_7 = fields.required("start_date")?;
        let field_8 = fields.required("sub_line_items")?;
        let field_9 = fields.required("tax_rate")?;
        let field_10 = fields.optional("unit_price")?;
        let field_11 = fields.optional("usage_breakdown")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_total: field_0,
            credit_unit: field_1,
            description: field_2,
            end_date: field_3,
            name: field_4,
            quantity: field_5,
            quoted_unit_price: field_6,
            start_date: field_7,
            sub_line_items: field_8,
            tax_rate: field_9,
            unit_price: field_10,
            usage_breakdown: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceLineItem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_total", &self.amount_total)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("end_date", &self.end_date)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "quoted_unit_price", &self.quoted_unit_price)?;
        out.put("start_date", &self.start_date)?;
        out.put("sub_line_items", &self.sub_line_items)?;
        out.put("tax_rate", &self.tax_rate)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::put_some(out, "usage_breakdown", &self.usage_breakdown)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceLineItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceLineItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
