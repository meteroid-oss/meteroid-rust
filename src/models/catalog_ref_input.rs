// this file is @generated

/// A catalog object as a response names it.
#[derive(Clone, Debug, PartialEq)]
pub struct CatalogRefInput {
    /// Its code, not read: the id names it.
    pub code: Option<Option<String>>,

    /// Its id.
    pub id: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CatalogRefInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            code: None,
            id: id.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CatalogRefInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("code")?;
        let field_1 = fields.required("id")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            id: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CatalogRefInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "code", &self.code)?;
        out.put("id", &self.id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CatalogRefInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CatalogRefInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
