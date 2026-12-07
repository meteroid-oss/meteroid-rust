// this file is @generated

/// An option of a draft: one way of buying the version ("Monthly", "Annual"), its prices named
/// by its `alias`. 20 a version at most.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionInput {
    /// Lowercase letters, digits, `-` and `_`; the name's slug when left out. Keep an option's
    /// alias from one version to the next: subscriptions name their option by it.
    pub alias: Option<Option<String>>,

    /// One option at most; the first is the default when none says so.
    pub default: Option<bool>,

    /// Sold when named, never advertised (off the pricing page and the portal); the default
    /// option is never hidden.
    pub hidden: Option<bool>,

    /// What a buyer reads, 1 to 255 characters.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OptionInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            alias: None,
            default: None,
            hidden: None,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `alias`.
    #[must_use]
    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.alias = Some(Some(alias.into()));
        self
    }

    /// Sends `alias` as `null`, clearing it.
    #[must_use]
    pub fn clear_alias(mut self) -> Self {
        self.alias = Some(None);
        self
    }

    /// Sets `default`.
    #[must_use]
    pub fn default(mut self, default: impl Into<bool>) -> Self {
        self.default = Some(default.into());
        self
    }

    /// Sets `hidden`.
    #[must_use]
    pub fn hidden(mut self, hidden: impl Into<bool>) -> Self {
        self.hidden = Some(hidden.into());
        self
    }
}

impl crate::models::codec::Decode for OptionInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("alias")?;
        let field_1 = fields.optional("default")?;
        let field_2 = fields.optional("hidden")?;
        let field_3 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            default: field_1,
            hidden: field_2,
            name: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OptionInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "default", &self.default)?;
        crate::models::codec::put_some(out, "hidden", &self.hidden)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OptionInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OptionInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
