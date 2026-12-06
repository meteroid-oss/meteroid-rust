// this file is @generated

/// A JSON merge patch of a credit note: its custom properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCreditNote {
    /// Merged into the note's: a key sent `null` is removed. Validated against the tenant's credit
    /// note custom property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateCreditNote {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            custom_properties: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateCreditNote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("custom_properties")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_properties: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateCreditNote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateCreditNote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateCreditNote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
