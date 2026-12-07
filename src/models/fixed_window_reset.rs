// this file is @generated
use super::unit::Unit;

/// Every `interval` `unit`s, counted from the subscription's start.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedWindowReset {
    /// At least 1.
    pub interval: i32,

    /// `fixed_window`: names this variant of `Reset`.
    pub r#type: String,

    /// The unit of the window.
    pub unit: Unit,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FixedWindowReset {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(interval: i32, unit: impl Into<Unit>) -> Self {
        Self {
            interval,
            r#type: "fixed_window".into(),
            unit: unit.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FixedWindowReset {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("interval")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.required("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            interval: field_0,
            r#type: field_1,
            unit: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FixedWindowReset {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("interval", &self.interval)?;
        out.put("type", &self.r#type)?;
        out.put("unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FixedWindowReset {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FixedWindowReset {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
