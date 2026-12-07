// this file is @generated

/// A merge patch: a field left out is unchanged; the lists replace. No field can be cleared.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateResourceType {
    /// Removing a value a resource or a row's condition uses is refused, the uses listed.
    pub attributes: Option<Option<std::collections::HashMap<String, Vec<String>>>>,

    /// The same clash check as on create; refused while a subscription for one of the type's
    /// resources prices a metric.
    pub keys: Option<Option<Vec<String>>>,

    pub name: Option<Option<String>>,

    pub plural_name: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateResourceType {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            attributes: None,
            keys: None,
            name: None,
            plural_name: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributes`.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, Vec<String>>>,
    ) -> Self {
        self.attributes = Some(Some(attributes.into()));
        self
    }

    /// Sends `attributes` as `null`, clearing it.
    #[must_use]
    pub fn clear_attributes(mut self) -> Self {
        self.attributes = Some(None);
        self
    }

    /// Sets `keys`.
    #[must_use]
    pub fn keys(mut self, keys: impl Into<Vec<String>>) -> Self {
        self.keys = Some(Some(keys.into()));
        self
    }

    /// Sends `keys` as `null`, clearing it.
    #[must_use]
    pub fn clear_keys(mut self) -> Self {
        self.keys = Some(None);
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

    /// Sets `plural_name`.
    #[must_use]
    pub fn plural_name(mut self, plural_name: impl Into<String>) -> Self {
        self.plural_name = Some(Some(plural_name.into()));
        self
    }

    /// Sends `plural_name` as `null`, clearing it.
    #[must_use]
    pub fn clear_plural_name(mut self) -> Self {
        self.plural_name = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateResourceType {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("attributes")?;
        let field_1 = fields.nullable("keys")?;
        let field_2 = fields.nullable("name")?;
        let field_3 = fields.nullable("plural_name")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            keys: field_1,
            name: field_2,
            plural_name: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateResourceType {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        crate::models::codec::put_some(out, "keys", &self.keys)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "plural_name", &self.plural_name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateResourceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
