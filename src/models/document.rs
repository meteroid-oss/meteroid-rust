// this file is @generated
use super::{
    document_coupon::DocumentCoupon, document_line::DocumentLine, document_tax::DocumentTax,
    document_type::DocumentType,
};

/// A document a change issues, its amounts in minor units, its lines as an invoice's read.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Document {
    /// What is left to pay once the customer's credit applies, in minor units.
    pub amount_due: Option<i64>,

    /// The coupons it applies; absent when none.
    pub coupons: Option<Vec<DocumentCoupon>>,

    /// ISO 4217.
    pub currency: String,

    /// What discounts and coupons take off, in minor units.
    pub discount: Option<i64>,

    /// Its lines, as an invoice's read.
    pub lines: Vec<DocumentLine>,

    /// The lines' total before discounts, credit and tax, in minor units.
    pub subtotal: Option<i64>,

    /// The tax, in minor units.
    pub tax: Option<i64>,

    /// Its tax by rate; absent when it has none.
    pub taxes: Option<Vec<DocumentTax>>,

    /// The total, tax included, in minor units.
    pub total: i64,

    /// What the document is.
    pub r#type: DocumentType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Document {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        lines: Vec<DocumentLine>,
        total: i64,
        r#type: impl Into<DocumentType>,
    ) -> Self {
        Self {
            amount_due: None,
            coupons: None,
            currency: currency.into(),
            discount: None,
            lines,
            subtotal: None,
            tax: None,
            taxes: None,
            total,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Document {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("amount_due")?;
        let field_1 = fields.optional("coupons")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.optional("discount")?;
        let field_4 = fields.required("lines")?;
        let field_5 = fields.optional("subtotal")?;
        let field_6 = fields.optional("tax")?;
        let field_7 = fields.optional("taxes")?;
        let field_8 = fields.required("total")?;
        let field_9 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_due: field_0,
            coupons: field_1,
            currency: field_2,
            discount: field_3,
            lines: field_4,
            subtotal: field_5,
            tax: field_6,
            taxes: field_7,
            total: field_8,
            r#type: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Document {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amount_due", &self.amount_due)?;
        crate::models::codec::put_some(out, "coupons", &self.coupons)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "discount", &self.discount)?;
        out.put("lines", &self.lines)?;
        crate::models::codec::put_some(out, "subtotal", &self.subtotal)?;
        crate::models::codec::put_some(out, "tax", &self.tax)?;
        crate::models::codec::put_some(out, "taxes", &self.taxes)?;
        out.put("total", &self.total)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Document {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Document {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
