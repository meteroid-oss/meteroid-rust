// this file is @generated

/// It moves to `plan`, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchWithoutPaymentMethodInput {
    /// The option, by alias; left out, the plan change picks it as one naming none.
    pub option: Option<String>,

    /// The plan, by code or id.
    pub plan: String,

    /// `switch`: names this variant of `TrialMissingPaymentMethodInput`.
    pub r#type: String,

    /// A published version's number; the active one when left out.
    pub version: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SwitchWithoutPaymentMethodInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(plan: impl Into<String>) -> Self {
        Self {
            option: None,
            plan: plan.into(),
            r#type: "switch".into(),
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

impl crate::models::codec::Decode for SwitchWithoutPaymentMethodInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("option")?;
        let field_1 = fields.required("plan")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.optional("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            option: field_0,
            plan: field_1,
            r#type: field_2,
            version: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SwitchWithoutPaymentMethodInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "option", &self.option)?;
        out.put("plan", &self.plan)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SwitchWithoutPaymentMethodInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SwitchWithoutPaymentMethodInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
