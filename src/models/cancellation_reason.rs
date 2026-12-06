// this file is @generated

/// A reason to offer the customer, in the tenant's order.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CancellationReason {
    pub id: String,

    pub label: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellationReason {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellationReason {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.required("label")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            label: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellationReason {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellationReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellationReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
