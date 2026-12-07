// this file is @generated
use super::{
    rollout_customers_input::RolloutCustomersInput, rollout_kind::RolloutKind,
    rollout_settings_input::RolloutSettingsInput,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateRollout {
    /// Only the subscriptions in these currencies; empty: every currency.
    pub currencies: Option<Vec<String>>,

    pub customers: Option<Option<RolloutCustomersInput>>,

    /// An indexation's percent: more than -100, at most 100, not 0.
    pub index_percent: Option<Option<rust_decimal::Decimal>>,

    pub kind: RolloutKind,

    /// 1 to 200 characters.
    pub name: String,

    /// A plan move archiving its source plan when scheduled; false by default.
    pub retire_source: Option<bool>,

    pub settings: Option<Option<RolloutSettingsInput>>,

    /// The plan whose live subscriptions move, by id or code.
    pub source_plan: String,

    /// Its versions whose subscriptions move; empty: every version but the target.
    pub source_versions: Option<Vec<i32>>,

    /// A move's plan, by id or code: the source plan when left out (a version move).
    pub target_plan: Option<Option<String>>,

    /// A move's published version of `target_plan`; its latest when left out.
    pub target_version: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateRollout {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        kind: impl Into<RolloutKind>,
        name: impl Into<String>,
        source_plan: impl Into<String>,
    ) -> Self {
        Self {
            currencies: None,
            customers: None,
            index_percent: None,
            kind: kind.into(),
            name: name.into(),
            retire_source: None,
            settings: None,
            source_plan: source_plan.into(),
            source_versions: None,
            target_plan: None,
            target_version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `currencies`.
    #[must_use]
    pub fn currencies(mut self, currencies: impl Into<Vec<String>>) -> Self {
        self.currencies = Some(currencies.into());
        self
    }

    /// Sets `customers`.
    #[must_use]
    pub fn customers(mut self, customers: impl Into<RolloutCustomersInput>) -> Self {
        self.customers = Some(Some(customers.into()));
        self
    }

    /// Sends `customers` as `null`, clearing it.
    #[must_use]
    pub fn clear_customers(mut self) -> Self {
        self.customers = Some(None);
        self
    }

    /// Sets `index_percent`.
    #[must_use]
    pub fn index_percent(mut self, index_percent: impl Into<rust_decimal::Decimal>) -> Self {
        self.index_percent = Some(Some(index_percent.into()));
        self
    }

    /// Sends `index_percent` as `null`, clearing it.
    #[must_use]
    pub fn clear_index_percent(mut self) -> Self {
        self.index_percent = Some(None);
        self
    }

    /// Sets `retire_source`.
    #[must_use]
    pub fn retire_source(mut self, retire_source: impl Into<bool>) -> Self {
        self.retire_source = Some(retire_source.into());
        self
    }

    /// Sets `settings`.
    #[must_use]
    pub fn settings(mut self, settings: impl Into<RolloutSettingsInput>) -> Self {
        self.settings = Some(Some(settings.into()));
        self
    }

    /// Sends `settings` as `null`, clearing it.
    #[must_use]
    pub fn clear_settings(mut self) -> Self {
        self.settings = Some(None);
        self
    }

    /// Sets `source_versions`.
    #[must_use]
    pub fn source_versions(mut self, source_versions: impl Into<Vec<i32>>) -> Self {
        self.source_versions = Some(source_versions.into());
        self
    }

    /// Sets `target_plan`.
    #[must_use]
    pub fn target_plan(mut self, target_plan: impl Into<String>) -> Self {
        self.target_plan = Some(Some(target_plan.into()));
        self
    }

    /// Sends `target_plan` as `null`, clearing it.
    #[must_use]
    pub fn clear_target_plan(mut self) -> Self {
        self.target_plan = Some(None);
        self
    }

    /// Sets `target_version`.
    #[must_use]
    pub fn target_version(mut self, target_version: impl Into<i32>) -> Self {
        self.target_version = Some(Some(target_version.into()));
        self
    }

    /// Sends `target_version` as `null`, clearing it.
    #[must_use]
    pub fn clear_target_version(mut self) -> Self {
        self.target_version = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateRollout {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("currencies")?;
        let field_1 = fields.nullable("customers")?;
        let field_2 = fields.nullable("index_percent")?;
        let field_3 = fields.required("kind")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("retire_source")?;
        let field_6 = fields.nullable("settings")?;
        let field_7 = fields.required("source_plan")?;
        let field_8 = fields.optional("source_versions")?;
        let field_9 = fields.nullable("target_plan")?;
        let field_10 = fields.nullable("target_version")?;
        let rest = fields.rest()?;
        Ok(Self {
            currencies: field_0,
            customers: field_1,
            index_percent: field_2,
            kind: field_3,
            name: field_4,
            retire_source: field_5,
            settings: field_6,
            source_plan: field_7,
            source_versions: field_8,
            target_plan: field_9,
            target_version: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateRollout {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currencies", &self.currencies)?;
        crate::models::codec::put_some(out, "customers", &self.customers)?;
        crate::models::codec::put_some(out, "index_percent", &self.index_percent)?;
        out.put("kind", &self.kind)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "retire_source", &self.retire_source)?;
        crate::models::codec::put_some(out, "settings", &self.settings)?;
        out.put("source_plan", &self.source_plan)?;
        crate::models::codec::put_some(out, "source_versions", &self.source_versions)?;
        crate::models::codec::put_some(out, "target_plan", &self.target_plan)?;
        crate::models::codec::put_some(out, "target_version", &self.target_version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateRollout {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateRollout {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
