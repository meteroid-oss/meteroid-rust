// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct MetricDimension {
    pub key: String,

    pub values: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MetricDimension {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: impl Into<String>, values: Vec<String>) -> Self {
        Self {
            key: key.into(),
            values,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MetricDimension {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("key")?;
        let field_1 = fields.required("values")?;
        let rest = fields.rest()?;
        Ok(Self {
            key: field_0,
            values: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MetricDimension {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("key", &self.key)?;
        out.put("values", &self.values)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MetricDimension {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MetricDimension {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
