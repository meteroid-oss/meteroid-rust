// this file is @generated

/// A product family to create.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateProductFamily {
    /// Unique per tenant, immutable; the name's slug when left out.
    pub code: Option<Option<String>>,

    /// 1 to 255 characters.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateProductFamily {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            code: None,
            name: name.into(),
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

impl crate::models::codec::Decode for CreateProductFamily {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("code")?;
        let field_1 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            name: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateProductFamily {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "code", &self.code)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateProductFamily {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateProductFamily {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
