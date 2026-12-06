// this file is @generated
use super::phase_input::PhaseInput;

/// The phases starting after today, replaced: those unchanged are kept.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineOpSetPhasesVariant {
    pub phases: Vec<PhaseInput>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineOpSetPhasesVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(phases: Vec<PhaseInput>) -> Self {
        Self {
            phases,
            r#type: "set_phases".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TimelineOpSetPhasesVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("phases")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            phases: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineOpSetPhasesVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("phases", &self.phases)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineOpSetPhasesVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineOpSetPhasesVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
