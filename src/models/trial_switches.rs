// this file is @generated
use super::plan_ref::PlanRef;

/// The subscription moves to `plan` at the trial's end.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TrialSwitches {
    /// The plan switched to, at its version.
    pub plan: PlanRef,

    /// `switch`: names this variant of `TrialAtEnd`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TrialSwitches {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(plan: PlanRef) -> Self {
        Self {
            plan,
            r#type: "switch".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TrialSwitches {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("plan")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            plan: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TrialSwitches {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("plan", &self.plan)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TrialSwitches {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TrialSwitches {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
