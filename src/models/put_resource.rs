// this file is @generated

/// The resource's name and attributes, replaced whole; its archive is unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PutResource {
    /// From the type's closed lists, without the type's code.
    pub attributes: Option<std::collections::HashMap<String, String>>,

    pub name: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PutResource {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            attributes: None,
            name: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributes`.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }
}

impl crate::models::codec::Decode for PutResource {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("attributes")?;
        let field_1 = fields.nullable("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            name: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PutResource {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PutResource {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PutResource {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
