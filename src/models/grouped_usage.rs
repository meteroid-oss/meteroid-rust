// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GroupedUsage {
    pub dimensions: std::collections::HashMap<String, String>,

    pub value: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GroupedUsage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        dimensions: std::collections::HashMap<String, String>,
        value: rust_decimal::Decimal,
    ) -> Self {
        Self {
            dimensions,
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for GroupedUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("dimensions")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            dimensions: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GroupedUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("dimensions", &self.dimensions)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GroupedUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GroupedUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
