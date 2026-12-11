// this file is @generated
use super::{
    line_billing::LineBilling, line_credits::LineCredits, line_kind::LineKind,
    product_ref::ProductRef, sub_line::SubLine,
};

/// A line of a document, as it was billed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DocumentLine {
    /// In minor units, before discounts and tax.
    pub amount: i64,

    /// How the charge it bills recurs; absent on a line written by hand.
    pub billing: Option<LineBilling>,

    /// The credit unit its usage is priced in, and what the customer's credits covered.
    pub credits: Option<LineCredits>,

    /// Printed under its name; absent when blank.
    pub description: Option<String>,

    /// The values of the dimensions a usage line is grouped by.
    pub dimensions: Option<std::collections::HashMap<String, String>>,

    /// The day after the last it bills: the period is `[start_date, end_date)`.
    pub end_date: chrono::NaiveDate,

    /// Its id within its document: a credit note names the invoice lines it credits by it, and a
    /// draft's edit the lines it keeps. A preview's lines have ids of their own, never issued.
    pub id: String,

    /// What the line bills.
    pub kind: LineKind,

    /// What one unit costs for a whole period, in the currency's major unit: `unit_price` on a
    /// line billed whole; absent on a prorated line whose units are not all priced alike.
    pub list_unit_price: Option<rust_decimal::Decimal>,

    /// As printed: the charge's name, or the name a line written by hand was given.
    pub name: String,

    /// The product billed; absent on a line written by hand.
    pub product: Option<ProductRef>,

    /// Billed for part of its period only (a change mid-period, a first period started late).
    pub prorated: bool,

    /// Absent on a line its `sub_lines` add up (tiers, packages, dimension rates).
    pub quantity: Option<rust_decimal::Decimal>,

    /// The first day the line bills.
    pub start_date: chrono::NaiveDate,

    /// Tiers, packages or dimension rates the line adds up.
    pub sub_lines: Option<Vec<SubLine>>,

    /// The tax on `taxable_amount`, in minor units.
    pub tax: i64,

    /// A percentage as a decimal string: `"20"` is 20%.
    pub tax_rate: rust_decimal::Decimal,

    /// What is taxed of `amount`, discounts and promotional credit taken off.
    pub taxable_amount: i64,

    /// `taxable_amount + tax`.
    pub total: i64,

    /// What each unit bills, in the currency's major unit: on a prorated line, `amount` over
    /// `quantity`. Absent as `quantity` is.
    pub unit_price: Option<rust_decimal::Decimal>,

    /// `unit_price` is a rate of `quantity`, an amount of money: `0.029` bills 2.9% of it.
    /// Present on such a line only.
    pub unit_price_is_rate: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DocumentLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        end_date: chrono::NaiveDate,
        id: impl Into<String>,
        kind: impl Into<LineKind>,
        name: impl Into<String>,
        prorated: bool,
        start_date: chrono::NaiveDate,
        tax: i64,
        tax_rate: rust_decimal::Decimal,
        taxable_amount: i64,
        total: i64,
    ) -> Self {
        Self {
            amount,
            billing: None,
            credits: None,
            description: None,
            dimensions: None,
            end_date,
            id: id.into(),
            kind: kind.into(),
            list_unit_price: None,
            name: name.into(),
            product: None,
            prorated,
            quantity: None,
            start_date,
            sub_lines: None,
            tax,
            tax_rate,
            taxable_amount,
            total,
            unit_price: None,
            unit_price_is_rate: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DocumentLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("billing")?;
        let field_2 = fields.optional("credits")?;
        let field_3 = fields.optional("description")?;
        let field_4 = fields.optional("dimensions")?;
        let field_5 = fields.required("end_date")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("kind")?;
        let field_8 = fields.optional("list_unit_price")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.optional("product")?;
        let field_11 = fields.required("prorated")?;
        let field_12 = fields.optional("quantity")?;
        let field_13 = fields.required("start_date")?;
        let field_14 = fields.optional("sub_lines")?;
        let field_15 = fields.required("tax")?;
        let field_16 = fields.required("tax_rate")?;
        let field_17 = fields.required("taxable_amount")?;
        let field_18 = fields.required("total")?;
        let field_19 = fields.optional("unit_price")?;
        let field_20 = fields.optional("unit_price_is_rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            billing: field_1,
            credits: field_2,
            description: field_3,
            dimensions: field_4,
            end_date: field_5,
            id: field_6,
            kind: field_7,
            list_unit_price: field_8,
            name: field_9,
            product: field_10,
            prorated: field_11,
            quantity: field_12,
            start_date: field_13,
            sub_lines: field_14,
            tax: field_15,
            tax_rate: field_16,
            taxable_amount: field_17,
            total: field_18,
            unit_price: field_19,
            unit_price_is_rate: field_20,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DocumentLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "billing", &self.billing)?;
        crate::models::codec::put_some(out, "credits", &self.credits)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "dimensions", &self.dimensions)?;
        out.put("end_date", &self.end_date)?;
        out.put("id", &self.id)?;
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "list_unit_price", &self.list_unit_price)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        out.put("prorated", &self.prorated)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "sub_lines", &self.sub_lines)?;
        out.put("tax", &self.tax)?;
        out.put("tax_rate", &self.tax_rate)?;
        out.put("taxable_amount", &self.taxable_amount)?;
        out.put("total", &self.total)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::put_some(out, "unit_price_is_rate", &self.unit_price_is_rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DocumentLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DocumentLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
