// this file is @generated

/// A resource type to create.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateResourceType {
    /// Each attribute with its closed list of values; none when left out.
    pub attributes: Option<std::collections::HashMap<String, Vec<String>>>,

    /// Lowercase letters, digits and underscores (`site`); immutable.
    pub code: String,

    /// At least one, the canonical first (`["site_id", "website_id"]`). A key another type holds
    /// is `409 code_taken` at `/keys`.
    pub keys: Vec<String>,

    /// What one is called (`Site`), 1 to 255 characters.
    pub name: String,

    /// What several are called (`Sites`).
    pub plural_name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateResourceType {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        keys: Vec<String>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
    ) -> Self {
        Self {
            attributes: None,
            code: code.into(),
            keys,
            name: name.into(),
            plural_name: plural_name.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributes`.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, Vec<String>>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }
}

impl crate::models::codec::Decode for CreateResourceType {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("attributes")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("keys")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("plural_name")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            code: field_1,
            keys: field_2,
            name: field_3,
            plural_name: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateResourceType {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        out.put("code", &self.code)?;
        out.put("keys", &self.keys)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateResourceType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateResourceType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
