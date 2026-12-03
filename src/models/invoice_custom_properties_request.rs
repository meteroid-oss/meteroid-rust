// this file is @generated

/// Merge update of an invoice's custom property values (send a key with `null` to remove it).
/// Allowed at any status — custom properties stay editable after the invoice is finalized.
#[derive(Clone, Debug, PartialEq)]
pub struct InvoiceCustomPropertiesRequest {
    pub custom_properties: serde_json::Value,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceCustomPropertiesRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(custom_properties: serde_json::Value) -> Self {
        Self {
            custom_properties,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceCustomPropertiesRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("custom_properties")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_properties: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceCustomPropertiesRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("custom_properties", &self.custom_properties)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceCustomPropertiesRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceCustomPropertiesRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
