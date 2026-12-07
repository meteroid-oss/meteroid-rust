// this file is @generated
use super::unmatched::Unmatched;

/// A merge patch of what a card may change: its name and what unmatched usage does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateRateCard {
    pub name: Option<Option<String>>,

    /// What usage no key matches does from then on.
    pub on_unmatched: Option<Option<Unmatched>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateRateCard {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: None,
            on_unmatched: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `on_unmatched`.
    #[must_use]
    pub fn on_unmatched(mut self, on_unmatched: impl Into<Unmatched>) -> Self {
        self.on_unmatched = Some(Some(on_unmatched.into()));
        self
    }

    /// Sends `on_unmatched` as `null`, clearing it.
    #[must_use]
    pub fn clear_on_unmatched(mut self) -> Self {
        self.on_unmatched = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateRateCard {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("name")?;
        let field_1 = fields.nullable("on_unmatched")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            on_unmatched: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateRateCard {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "on_unmatched", &self.on_unmatched)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateRateCard {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateRateCard {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
