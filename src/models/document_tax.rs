// this file is @generated
use super::tax_exemption::TaxExemption;

/// One rate of the document's tax.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DocumentTax {
    /// The tax at this rate, in minor units: negative on a credit note.
    pub amount: i64,

    /// Why the rate is 0; absent on a tax applied.
    pub exemption: Option<TaxExemption>,

    /// The legal mention of the exemption.
    pub exemption_reason: Option<String>,

    /// As printed (`VAT 20%`).
    pub name: String,

    /// A percentage as a decimal string: `"20"` is 20%.
    pub rate: rust_decimal::Decimal,

    /// The rate's accounting code.
    pub reference: Option<String>,

    /// What the rate applies to, in minor units: negative on a credit note, and where credit or
    /// proration lines net below zero.
    pub taxable_amount: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DocumentTax {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        name: impl Into<String>,
        rate: rust_decimal::Decimal,
        taxable_amount: i64,
    ) -> Self {
        Self {
            amount,
            exemption: None,
            exemption_reason: None,
            name: name.into(),
            rate,
            reference: None,
            taxable_amount,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DocumentTax {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("exemption")?;
        let field_2 = fields.optional("exemption_reason")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("rate")?;
        let field_5 = fields.optional("reference")?;
        let field_6 = fields.required("taxable_amount")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            exemption: field_1,
            exemption_reason: field_2,
            name: field_3,
            rate: field_4,
            reference: field_5,
            taxable_amount: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DocumentTax {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "exemption", &self.exemption)?;
        crate::models::codec::put_some(out, "exemption_reason", &self.exemption_reason)?;
        out.put("name", &self.name)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        out.put("taxable_amount", &self.taxable_amount)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DocumentTax {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DocumentTax {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
