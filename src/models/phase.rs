// this file is @generated
use super::{
    phase_add_on::PhaseAddOn, phase_charge::PhaseCharge, phase_minimum::PhaseMinimum,
    phase_promotion::PhasePromotion, phase_seat_floor::PhaseSeatFloor,
    subscription_phase_id::SubscriptionPhaseId,
};

/// A dated stretch of the subscription with its own terms.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Phase {
    pub add_ons: Vec<PhaseAddOn>,

    pub charges: Vec<PhaseCharge>,

    /// The next phase's start; none for the last.
    pub end_date: Option<chrono::NaiveDate>,

    pub id: SubscriptionPhaseId,

    pub label: Option<String>,

    pub min_seats: Vec<PhaseSeatFloor>,

    pub minimum: PhaseMinimum,

    pub option: Option<String>,

    pub plan_version: Option<String>,

    pub promotions: Vec<PhasePromotion>,

    pub prorated: bool,

    pub sequence: i32,

    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Phase {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<PhaseAddOn>,
        charges: Vec<PhaseCharge>,
        id: impl Into<SubscriptionPhaseId>,
        min_seats: Vec<PhaseSeatFloor>,
        minimum: impl Into<PhaseMinimum>,
        promotions: Vec<PhasePromotion>,
        prorated: bool,
        sequence: i32,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            add_ons,
            charges,
            end_date: None,
            id: id.into(),
            label: None,
            min_seats,
            minimum: minimum.into(),
            option: None,
            plan_version: None,
            promotions,
            prorated,
            sequence,
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Phase {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("charges")?;
        let field_2 = fields.optional("end_date")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.optional("label")?;
        let field_5 = fields.required("min_seats")?;
        let field_6 = fields.required("minimum")?;
        let field_7 = fields.optional("option")?;
        let field_8 = fields.optional("plan_version")?;
        let field_9 = fields.required("promotions")?;
        let field_10 = fields.required("prorated")?;
        let field_11 = fields.required("sequence")?;
        let field_12 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            charges: field_1,
            end_date: field_2,
            id: field_3,
            label: field_4,
            min_seats: field_5,
            minimum: field_6,
            option: field_7,
            plan_version: field_8,
            promotions: field_9,
            prorated: field_10,
            sequence: field_11,
            start_date: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Phase {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("charges", &self.charges)?;
        out.put("end_date", &self.end_date)?;
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        out.put("min_seats", &self.min_seats)?;
        out.put("minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "plan_version", &self.plan_version)?;
        out.put("promotions", &self.promotions)?;
        out.put("prorated", &self.prorated)?;
        out.put("sequence", &self.sequence)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Phase {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Phase {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
