// this file is @generated
use super::plan_id::PlanId;

/// The plan's trial, the same on every version: a create or replace sets it at once (a replace
/// sent without one removes it), a read shows the plan's trial whatever version it reads.
#[derive(Clone, Debug, PartialEq)]
pub struct TrialConfig {
    pub duration_days: i32,

    /// Nothing is billed during it: `true` for every trial written now. A trial recorded billed
    /// before reads `false`, accepted back unchanged on a replace; any other `false` is refused
    /// (`422`).
    pub is_free: bool,

    pub trialing_plan_id: Option<PlanId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialConfig {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(duration_days: i32, is_free: bool) -> Self {
        Self {
            duration_days,
            is_free,
            trialing_plan_id: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `trialing_plan_id`.
    #[must_use]
    pub fn trialing_plan_id(mut self, trialing_plan_id: impl Into<PlanId>) -> Self {
        self.trialing_plan_id = Some(trialing_plan_id.into());
        self
    }
}

impl crate::models::codec::Decode for TrialConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("duration_days")?;
        let field_1 = fields.required("is_free")?;
        let field_2 = fields.optional("trialing_plan_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            duration_days: field_0,
            is_free: field_1,
            trialing_plan_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("duration_days", &self.duration_days)?;
        out.put("is_free", &self.is_free)?;
        crate::models::codec::put_some(out, "trialing_plan_id", &self.trialing_plan_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
