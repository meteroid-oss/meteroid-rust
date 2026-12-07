// this file is @generated
use super::adoption_milestone::AdoptionMilestone;

/// Where the customer stands.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerAdoption {
    pub activated_at: Option<String>,

    /// The step your definition calls Activated.
    pub activated_step: String,

    /// When the states were last computed; absent before the first pass.
    pub computed_at: Option<String>,

    /// The definition the state was computed under; 0 is the default one.
    pub definition_version: i32,

    pub first_paid_at: Option<String>,

    pub milestones: Vec<AdoptionMilestone>,

    /// The step the customer has not reached.
    pub next_step: Option<String>,

    /// The last step reached.
    pub stage: Option<String>,

    /// `payment_failed`, `invoice_overdue`, `checkout_abandoned`, `signed_not_billing`,
    /// `quote_idle`, `no_usage` or `no_progress`, when stalled.
    pub stall_reason: Option<String>,

    pub stalled_since: Option<String>,

    /// `in_progress`, `stalled` or `completed`; absent until it is first computed (hourly).
    pub status: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerAdoption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        activated_step: impl Into<String>,
        definition_version: i32,
        milestones: Vec<AdoptionMilestone>,
    ) -> Self {
        Self {
            activated_at: None,
            activated_step: activated_step.into(),
            computed_at: None,
            definition_version,
            first_paid_at: None,
            milestones,
            next_step: None,
            stage: None,
            stall_reason: None,
            stalled_since: None,
            status: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerAdoption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.required("activated_step")?;
        let field_2 = fields.optional("computed_at")?;
        let field_3 = fields.required("definition_version")?;
        let field_4 = fields.optional("first_paid_at")?;
        let field_5 = fields.required("milestones")?;
        let field_6 = fields.optional("next_step")?;
        let field_7 = fields.optional("stage")?;
        let field_8 = fields.optional("stall_reason")?;
        let field_9 = fields.optional("stalled_since")?;
        let field_10 = fields.optional("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            activated_step: field_1,
            computed_at: field_2,
            definition_version: field_3,
            first_paid_at: field_4,
            milestones: field_5,
            next_step: field_6,
            stage: field_7,
            stall_reason: field_8,
            stalled_since: field_9,
            status: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerAdoption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        out.put("activated_step", &self.activated_step)?;
        crate::models::codec::put_some(out, "computed_at", &self.computed_at)?;
        out.put("definition_version", &self.definition_version)?;
        crate::models::codec::put_some(out, "first_paid_at", &self.first_paid_at)?;
        out.put("milestones", &self.milestones)?;
        crate::models::codec::put_some(out, "next_step", &self.next_step)?;
        crate::models::codec::put_some(out, "stage", &self.stage)?;
        crate::models::codec::put_some(out, "stall_reason", &self.stall_reason)?;
        crate::models::codec::put_some(out, "stalled_since", &self.stalled_since)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerAdoption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerAdoption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
