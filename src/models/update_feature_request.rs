// this file is @generated
use super::feature_policy::FeaturePolicy;

/// Partial update. Code, kind and product are immutable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateFeatureRequest {
    /// Omit to leave unchanged; send `null` to clear.
    pub description: Option<Option<String>>,

    /// Numbers only.
    pub higher_is_better: Option<Option<bool>>,

    /// Moves the rows on the feature's level with it. `null`: the customer.
    pub level: Option<Option<String>>,

    pub name: Option<Option<String>>,

    pub policy: Option<Option<FeaturePolicy>>,

    /// Selects only. An option a row still uses can't be removed.
    pub select_options: Option<Option<Vec<String>>>,

    pub select_ordered: Option<Option<bool>>,

    pub unit: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateFeatureRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            higher_is_better: None,
            level: None,
            name: None,
            policy: None,
            select_options: None,
            select_ordered: None,
            unit: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `higher_is_better`.
    #[must_use]
    pub fn higher_is_better(mut self, higher_is_better: impl Into<bool>) -> Self {
        self.higher_is_better = Some(Some(higher_is_better.into()));
        self
    }

    /// Sends `higher_is_better` as `null`, clearing it.
    #[must_use]
    pub fn clear_higher_is_better(mut self) -> Self {
        self.higher_is_better = Some(None);
        self
    }

    /// Sets `level`.
    #[must_use]
    pub fn level(mut self, level: impl Into<String>) -> Self {
        self.level = Some(Some(level.into()));
        self
    }

    /// Sends `level` as `null`, clearing it.
    #[must_use]
    pub fn clear_level(mut self) -> Self {
        self.level = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<FeaturePolicy>) -> Self {
        self.policy = Some(Some(policy.into()));
        self
    }

    /// Sends `policy` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy(mut self) -> Self {
        self.policy = Some(None);
        self
    }

    /// Sets `select_options`.
    #[must_use]
    pub fn select_options(mut self, select_options: impl Into<Vec<String>>) -> Self {
        self.select_options = Some(Some(select_options.into()));
        self
    }

    /// Sends `select_options` as `null`, clearing it.
    #[must_use]
    pub fn clear_select_options(mut self) -> Self {
        self.select_options = Some(None);
        self
    }

    /// Sets `select_ordered`.
    #[must_use]
    pub fn select_ordered(mut self, select_ordered: impl Into<bool>) -> Self {
        self.select_ordered = Some(Some(select_ordered.into()));
        self
    }

    /// Sends `select_ordered` as `null`, clearing it.
    #[must_use]
    pub fn clear_select_ordered(mut self) -> Self {
        self.select_ordered = Some(None);
        self
    }

    /// Sets `unit`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(Some(unit.into()));
        self
    }

    /// Sends `unit` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit(mut self) -> Self {
        self.unit = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateFeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("higher_is_better")?;
        let field_2 = fields.nullable("level")?;
        let field_3 = fields.nullable("name")?;
        let field_4 = fields.nullable("policy")?;
        let field_5 = fields.nullable("select_options")?;
        let field_6 = fields.nullable("select_ordered")?;
        let field_7 = fields.nullable("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            higher_is_better: field_1,
            level: field_2,
            name: field_3,
            policy: field_4,
            select_options: field_5,
            select_ordered: field_6,
            unit: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateFeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "higher_is_better", &self.higher_is_better)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "select_options", &self.select_options)?;
        crate::models::codec::put_some(out, "select_ordered", &self.select_ordered)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateFeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateFeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
