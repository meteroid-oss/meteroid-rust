// this file is @generated

/// The subscriptions for a resource of `resource_type` bill the usage of the events naming it;
/// the customer's bill the rest.
#[derive(Clone, Debug, PartialEq)]
pub struct ResourceTypeAttribution {
    /// The event property holding the resource's key; none: the type's keys.
    pub property: Option<String>,

    /// The resource type, by code (id or code on input).
    pub resource_type: String,

    /// `resource_type`: names this variant of `AttributedTo`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ResourceTypeAttribution {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(resource_type: impl Into<String>) -> Self {
        Self {
            property: None,
            resource_type: resource_type.into(),
            r#type: "resource_type".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `property`.
    #[must_use]
    pub fn property(mut self, property: impl Into<String>) -> Self {
        self.property = Some(property.into());
        self
    }
}

impl crate::models::codec::Decode for ResourceTypeAttribution {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("property")?;
        let field_1 = fields.required("resource_type")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            property: field_0,
            resource_type: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ResourceTypeAttribution {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "property", &self.property)?;
        out.put("resource_type", &self.resource_type)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ResourceTypeAttribution {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ResourceTypeAttribution {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
