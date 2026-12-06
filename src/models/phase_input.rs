// this file is @generated
use super::{
    phase_add_on::PhaseAddOn, phase_charge::PhaseCharge, phase_minimum::PhaseMinimum,
    phase_plan::PhasePlan, phase_promotion_input::PhasePromotionInput,
    phase_seat_floor::PhaseSeatFloor,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseInput {
    /// Every add-on it adds, prices or removes: one it leaves out is held as before any phase.
    pub add_ons: Option<Vec<PhaseAddOn>>,

    /// Every charge the phase prices, adds or removes: one it leaves out bills its price before
    /// any phase.
    pub charges: Option<Vec<PhaseCharge>>,

    pub label: Option<Option<String>>,

    pub min_seats: Option<Vec<PhaseSeatFloor>>,

    pub minimum: Option<PhaseMinimum>,

    pub plan: Option<Option<PhasePlan>>,

    /// Discounts, credit and features over the phase, given as its own offer.
    pub promotions: Option<Vec<PhasePromotionInput>>,

    /// Starts within a period, the period settled on its day.
    pub prorated: Option<bool>,

    /// A renewal of the subscription; any day when `prorated`.
    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(start_date: chrono::NaiveDate) -> Self {
        Self {
            add_ons: None,
            charges: None,
            label: None,
            min_seats: None,
            minimum: None,
            plan: None,
            promotions: None,
            prorated: None,
            start_date,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<PhaseAddOn>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `charges`.
    #[must_use]
    pub fn charges(mut self, charges: impl Into<Vec<PhaseCharge>>) -> Self {
        self.charges = Some(charges.into());
        self
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Some(label.into()));
        self
    }

    /// Sends `label` as `null`, clearing it.
    #[must_use]
    pub fn clear_label(mut self) -> Self {
        self.label = Some(None);
        self
    }

    /// Sets `min_seats`.
    #[must_use]
    pub fn min_seats(mut self, min_seats: impl Into<Vec<PhaseSeatFloor>>) -> Self {
        self.min_seats = Some(min_seats.into());
        self
    }

    /// Sets `minimum`.
    #[must_use]
    pub fn minimum(mut self, minimum: impl Into<PhaseMinimum>) -> Self {
        self.minimum = Some(minimum.into());
        self
    }

    /// Sets `plan`.
    #[must_use]
    pub fn plan(mut self, plan: impl Into<PhasePlan>) -> Self {
        self.plan = Some(Some(plan.into()));
        self
    }

    /// Sends `plan` as `null`, clearing it.
    #[must_use]
    pub fn clear_plan(mut self) -> Self {
        self.plan = Some(None);
        self
    }

    /// Sets `promotions`.
    #[must_use]
    pub fn promotions(mut self, promotions: impl Into<Vec<PhasePromotionInput>>) -> Self {
        self.promotions = Some(promotions.into());
        self
    }

    /// Sets `prorated`.
    #[must_use]
    pub fn prorated(mut self, prorated: impl Into<bool>) -> Self {
        self.prorated = Some(prorated.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.optional("charges")?;
        let field_2 = fields.nullable("label")?;
        let field_3 = fields.optional("min_seats")?;
        let field_4 = fields.optional("minimum")?;
        let field_5 = fields.nullable("plan")?;
        let field_6 = fields.optional("promotions")?;
        let field_7 = fields.optional("prorated")?;
        let field_8 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            charges: field_1,
            label: field_2,
            min_seats: field_3,
            minimum: field_4,
            plan: field_5,
            promotions: field_6,
            prorated: field_7,
            start_date: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        crate::models::codec::put_some(out, "min_seats", &self.min_seats)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        crate::models::codec::put_some(out, "promotions", &self.promotions)?;
        crate::models::codec::put_some(out, "prorated", &self.prorated)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
