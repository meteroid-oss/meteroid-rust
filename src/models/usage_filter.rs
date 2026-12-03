// this file is @generated

/// Deprecated: usage filters are replaced by resources. A subscription for a resource
/// (`resource_id`) bills the events of the metrics attributed to its type that carry its key.
#[derive(Clone, Debug, PartialEq)]
pub struct UsageFilter {
    /// Event property name, e.g. `api_key`.
    pub property: String,

    /// Value the property must have.
    pub value: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageFilter {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(property: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            property: property.into(),
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageFilter {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("property")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            property: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageFilter {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("property", &self.property)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageFilter {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageFilter {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
