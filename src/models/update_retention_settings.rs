// this file is @generated

/// A merge patch of the settings: a field left out is unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateRetentionSettings {
    /// Turning the flow on needs it in your plan; turning it off never does.
    pub enabled: Option<Option<bool>>,

    /// 0 to 3650.
    pub offer_cooldown_days: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateRetentionSettings {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            enabled: None,
            offer_cooldown_days: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `enabled`.
    #[must_use]
    pub fn enabled(mut self, enabled: impl Into<bool>) -> Self {
        self.enabled = Some(Some(enabled.into()));
        self
    }

    /// Sends `enabled` as `null`, clearing it.
    #[must_use]
    pub fn clear_enabled(mut self) -> Self {
        self.enabled = Some(None);
        self
    }

    /// Sets `offer_cooldown_days`.
    #[must_use]
    pub fn offer_cooldown_days(mut self, offer_cooldown_days: impl Into<i32>) -> Self {
        self.offer_cooldown_days = Some(Some(offer_cooldown_days.into()));
        self
    }

    /// Sends `offer_cooldown_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer_cooldown_days(mut self) -> Self {
        self.offer_cooldown_days = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateRetentionSettings {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("enabled")?;
        let field_1 = fields.nullable("offer_cooldown_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            offer_cooldown_days: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateRetentionSettings {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "enabled", &self.enabled)?;
        crate::models::codec::put_some(out, "offer_cooldown_days", &self.offer_cooldown_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateRetentionSettings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateRetentionSettings {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
