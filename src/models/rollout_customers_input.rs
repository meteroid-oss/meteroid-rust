// this file is @generated

/// The customers kept or set apart, each by id, external id or billing email.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RolloutCustomersInput {
    pub exclude: Option<Vec<String>>,

    /// Only these customers; none: every customer.
    pub include: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutCustomersInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            exclude: None,
            include: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `exclude`.
    #[must_use]
    pub fn exclude(mut self, exclude: impl Into<Vec<String>>) -> Self {
        self.exclude = Some(exclude.into());
        self
    }

    /// Sets `include`.
    #[must_use]
    pub fn include(mut self, include: impl Into<Vec<String>>) -> Self {
        self.include = Some(include.into());
        self
    }
}

impl crate::models::codec::Decode for RolloutCustomersInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("exclude")?;
        let field_1 = fields.optional("include")?;
        let rest = fields.rest()?;
        Ok(Self {
            exclude: field_0,
            include: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RolloutCustomersInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "exclude", &self.exclude)?;
        crate::models::codec::put_some(out, "include", &self.include)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutCustomersInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutCustomersInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
