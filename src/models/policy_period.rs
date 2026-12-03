// this file is @generated
use super::calendar_unit::CalendarUnit;

/// The length of a calendar, fixed or sliding window.
#[derive(Clone, Debug, PartialEq)]
pub struct PolicyPeriod {
    pub interval: i32,

    pub unit: CalendarUnit,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PolicyPeriod {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(interval: i32, unit: impl Into<CalendarUnit>) -> Self {
        Self {
            interval,
            unit: unit.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PolicyPeriod {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("interval")?;
        let field_1 = fields.required("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            interval: field_0,
            unit: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PolicyPeriod {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("interval", &self.interval)?;
        out.put("unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PolicyPeriod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PolicyPeriod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
