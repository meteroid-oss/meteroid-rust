// this file is @generated

/// Whether the cancel flow runs, and how long a customer offered to stay waits for another offer.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionSettings {
    /// The flow runs for a cancelling subscription; `false`: it is cancelled directly.
    pub enabled: bool,

    /// Days after a customer was offered to stay before they may be offered again, 0 to 3650.
    pub offer_cooldown_days: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionSettings {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(enabled: bool, offer_cooldown_days: i32) -> Self {
        Self {
            enabled,
            offer_cooldown_days,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionSettings {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("enabled")?;
        let field_1 = fields.required("offer_cooldown_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            offer_cooldown_days: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionSettings {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("enabled", &self.enabled)?;
        out.put("offer_cooldown_days", &self.offer_cooldown_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionSettings {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionSettings {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
