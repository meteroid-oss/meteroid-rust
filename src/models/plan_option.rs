// this file is @generated

/// What a buyer picks when buying the version ("Monthly", "Annual", "Startup").
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanOption {
    /// The handle prices and subscriptions name it by, kept across versions.
    pub alias: String,

    /// Sold when no option is named; always the first, never hidden.
    pub default: bool,

    /// Sold when named, never advertised (off the pricing page and the portal).
    pub hidden: bool,

    /// What a buyer reads, on the pricing page, the portal and invoices.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanOption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        alias: impl Into<String>,
        default: bool,
        hidden: bool,
        name: impl Into<String>,
    ) -> Self {
        Self {
            alias: alias.into(),
            default,
            hidden,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanOption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("alias")?;
        let field_1 = fields.required("default")?;
        let field_2 = fields.required("hidden")?;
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

impl crate::models::codec::Encode for PlanOption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("alias", &self.alias)?;
        out.put("default", &self.default)?;
        out.put("hidden", &self.hidden)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
