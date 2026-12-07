// this file is @generated

/// An option of the page's switch ("Monthly", "Annual").
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PageOption {
    /// The option's alias, as `?option=` takes it.
    pub alias: String,

    /// What a visitor reads.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PageOption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(alias: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            alias: alias.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PageOption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("alias")?;
        let field_1 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            name: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PageOption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("alias", &self.alias)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PageOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PageOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
