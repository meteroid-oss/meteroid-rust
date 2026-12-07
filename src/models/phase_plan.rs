// this file is @generated

/// The plan a phase switches to, priced from the phase's start.
#[derive(Clone, Debug, PartialEq)]
pub struct PhasePlan {
    /// By alias; none: the subscription's alias when the version has it, else the default.
    pub option: Option<String>,

    /// By its id or its code.
    pub plan: String,

    /// The published version; none: the active one.
    pub version: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhasePlan {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(plan: impl Into<String>) -> Self {
        Self {
            option: None,
            plan: plan.into(),
            version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `option`.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(option.into());
        self
    }

    /// Sets `version`.
    #[must_use]
    pub fn version(mut self, version: impl Into<i32>) -> Self {
        self.version = Some(version.into());
        self
    }
}

impl crate::models::codec::Decode for PhasePlan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("option")?;
        let field_1 = fields.required("plan")?;
        let field_2 = fields.optional("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            option: field_0,
            plan: field_1,
            version: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhasePlan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "option", &self.option)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhasePlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhasePlan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
