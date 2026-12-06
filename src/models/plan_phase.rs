// this file is @generated
use super::{
    phase_add_on::PhaseAddOn, phase_charge::PhaseCharge, phase_minimum::PhaseMinimum,
    phase_plan::PhasePlan, phase_promotion::PhasePromotion, phase_seat_floor::PhaseSeatFloor,
};

/// A phase of a version's template, from `offset_months` after a subscription's billing start.
/// The version's own charges are named by product code (`plan_charge`) where the version bills
/// the product once, else by id.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanPhase {
    pub add_ons: Vec<PhaseAddOn>,

    pub charges: Vec<PhaseCharge>,

    pub label: Option<String>,

    pub min_seats: Vec<PhaseSeatFloor>,

    pub minimum: PhaseMinimum,

    pub offset_months: i32,

    /// The plan switched to from the phase's start.
    pub plan: Option<PhasePlan>,

    pub promotions: Vec<PhasePromotion>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanPhase {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<PhaseAddOn>,
        charges: Vec<PhaseCharge>,
        min_seats: Vec<PhaseSeatFloor>,
        minimum: impl Into<PhaseMinimum>,
        offset_months: i32,
        promotions: Vec<PhasePromotion>,
    ) -> Self {
        Self {
            add_ons,
            charges,
            label: None,
            min_seats,
            minimum: minimum.into(),
            offset_months,
            plan: None,
            promotions,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets `plan`.
    #[must_use]
    pub fn plan(mut self, plan: impl Into<PhasePlan>) -> Self {
        self.plan = Some(plan.into());
        self
    }
}

impl crate::models::codec::Decode for PlanPhase {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("charges")?;
        let field_2 = fields.optional("label")?;
        let field_3 = fields.required("min_seats")?;
        let field_4 = fields.required("minimum")?;
        let field_5 = fields.required("offset_months")?;
        let field_6 = fields.optional("plan")?;
        let field_7 = fields.required("promotions")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            charges: field_1,
            label: field_2,
            min_seats: field_3,
            minimum: field_4,
            offset_months: field_5,
            plan: field_6,
            promotions: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanPhase {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("charges", &self.charges)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        out.put("min_seats", &self.min_seats)?;
        out.put("minimum", &self.minimum)?;
        out.put("offset_months", &self.offset_months)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        out.put("promotions", &self.promotions)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanPhase {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanPhase {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
