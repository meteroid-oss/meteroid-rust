// this file is @generated

/// A sub-line of an invoice line credited: how many of its units.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditedSubLine {
    /// Units of the sub-line credited, positive, as a decimal string.
    pub quantity: rust_decimal::Decimal,

    /// The sub-line, by its `id` (`lines[].sub_lines[].id` of the invoice).
    pub sub_line: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditedSubLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quantity: rust_decimal::Decimal, sub_line: impl Into<String>) -> Self {
        Self {
            quantity,
            sub_line: sub_line.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditedSubLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("quantity")?;
        let field_1 = fields.required("sub_line")?;
        let rest = fields.rest()?;
        Ok(Self {
            quantity: field_0,
            sub_line: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditedSubLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("quantity", &self.quantity)?;
        out.put("sub_line", &self.sub_line)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditedSubLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditedSubLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
