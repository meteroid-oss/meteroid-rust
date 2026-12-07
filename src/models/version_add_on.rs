// this file is @generated

/// An add-on the version offers.
#[derive(Clone, Debug, PartialEq)]
pub struct VersionAddOn {
    /// The add-on, by code (id or code on input).
    pub add_on: String,

    /// How many of it a subscription may hold; overrides the add-on's own.
    pub max_instances: Option<i32>,

    /// Customers may add it themselves (portal, checkout); overrides the add-on's own.
    pub self_serviceable: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl VersionAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: impl Into<String>) -> Self {
        Self {
            add_on: add_on.into(),
            max_instances: None,
            self_serviceable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max_instances`.
    #[must_use]
    pub fn max_instances(mut self, max_instances: impl Into<i32>) -> Self {
        self.max_instances = Some(max_instances.into());
        self
    }

    /// Sets `self_serviceable`.
    #[must_use]
    pub fn self_serviceable(mut self, self_serviceable: impl Into<bool>) -> Self {
        self.self_serviceable = Some(self_serviceable.into());
        self
    }
}

impl crate::models::codec::Decode for VersionAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.optional("max_instances")?;
        let field_2 = fields.optional("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            max_instances: field_1,
            self_serviceable: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for VersionAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "max_instances", &self.max_instances)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for VersionAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for VersionAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
