// this file is @generated

/// A tax rate applied to this customer's invoices in place of the computed ones.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomTaxRate {
    /// The tax's name, printed on the invoice (`VAT`, `GST`).
    pub name: String,

    /// A percentage as a decimal string: `"20"` is 20%.
    pub rate: rust_decimal::Decimal,

    /// The tax's accounting code, kept on the invoice's tax breakdown.
    pub tax_code: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomTaxRate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        rate: rust_decimal::Decimal,
        tax_code: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            rate,
            tax_code: tax_code.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomTaxRate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("name")?;
        let field_1 = fields.required("rate")?;
        let field_2 = fields.required("tax_code")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            rate: field_1,
            tax_code: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomTaxRate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("name", &self.name)?;
        out.put("rate", &self.rate)?;
        out.put("tax_code", &self.tax_code)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomTaxRate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomTaxRate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
