// this file is @generated
use super::create_phase::CreatePhase;

/// A draft's phase template, replaced whole: `[]` removes it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPhasesInput {
    /// In any order; each `offset_months` once.
    pub phases: Vec<CreatePhase>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanPhasesInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(phases: Vec<CreatePhase>) -> Self {
        Self {
            phases,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanPhasesInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("phases")?;
        let rest = fields.rest()?;
        Ok(Self {
            phases: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanPhasesInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("phases", &self.phases)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanPhasesInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanPhasesInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
