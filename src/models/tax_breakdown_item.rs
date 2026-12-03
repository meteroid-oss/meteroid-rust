// this file is @generated
use super::tax_exemption_type::TaxExemptionType;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TaxBreakdownItem {
    /// Free-text legal exemption mention (EU exempt/reverse-charge invoices).
    pub exemption_reason: Option<String>,

    pub exemption_type: Option<TaxExemptionType>,

    pub name: String,

    pub tax_amount: i64,

    pub tax_rate: rust_decimal::Decimal,

    /// Accounting/reporting code of the tax rate for this line, for exports.
    pub tax_reference: Option<String>,

    pub taxable_amount: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TaxBreakdownItem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        tax_amount: i64,
        tax_rate: rust_decimal::Decimal,
        taxable_amount: i64,
    ) -> Self {
        Self {
            exemption_reason: None,
            exemption_type: None,
            name: name.into(),
            tax_amount,
            tax_rate,
            tax_reference: None,
            taxable_amount,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TaxBreakdownItem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("exemption_reason")?;
        let field_1 = fields.optional("exemption_type")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.required("tax_amount")?;
        let field_4 = fields.required("tax_rate")?;
        let field_5 = fields.optional("tax_reference")?;
        let field_6 = fields.required("taxable_amount")?;
        let rest = fields.rest()?;
        Ok(Self {
            exemption_reason: field_0,
            exemption_type: field_1,
            name: field_2,
            tax_amount: field_3,
            tax_rate: field_4,
            tax_reference: field_5,
            taxable_amount: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TaxBreakdownItem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "exemption_reason", &self.exemption_reason)?;
        crate::models::codec::put_some(out, "exemption_type", &self.exemption_type)?;
        out.put("name", &self.name)?;
        out.put("tax_amount", &self.tax_amount)?;
        out.put("tax_rate", &self.tax_rate)?;
        crate::models::codec::put_some(out, "tax_reference", &self.tax_reference)?;
        out.put("taxable_amount", &self.taxable_amount)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TaxBreakdownItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TaxBreakdownItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
