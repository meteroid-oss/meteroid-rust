// this file is @generated
use super::{
    offer_eligibility::OfferEligibility, offer_grant_input::OfferGrantInput,
    offer_trial_input::OfferTrialInput,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateOffer {
    /// Unique per tenant, immutable; the name's slug when left out.
    pub code: Option<Option<String>>,

    /// 1,000 characters at most.
    pub description: Option<Option<String>>,

    /// `{"once_per": "offer"}` when left out.
    pub eligibility: Option<Option<OfferEligibility>>,

    /// 50 at most. An offer gives a trial, grants or both.
    pub grants: Option<Vec<OfferGrantInput>>,

    /// 1 to 200 characters.
    pub name: String,

    /// Left out, the offer gives its grants only.
    pub trial: Option<Option<OfferTrialInput>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            code: None,
            description: None,
            eligibility: None,
            grants: None,
            name: name.into(),
            trial: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `eligibility`.
    #[must_use]
    pub fn eligibility(mut self, eligibility: impl Into<OfferEligibility>) -> Self {
        self.eligibility = Some(Some(eligibility.into()));
        self
    }

    /// Sends `eligibility` as `null`, clearing it.
    #[must_use]
    pub fn clear_eligibility(mut self) -> Self {
        self.eligibility = Some(None);
        self
    }

    /// Sets `grants`.
    #[must_use]
    pub fn grants(mut self, grants: impl Into<Vec<OfferGrantInput>>) -> Self {
        self.grants = Some(grants.into());
        self
    }

    /// Sets `trial`.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<OfferTrialInput>) -> Self {
        self.trial = Some(Some(trial.into()));
        self
    }

    /// Sends `trial` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial(mut self) -> Self {
        self.trial = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("code")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("eligibility")?;
        let field_3 = fields.optional("grants")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.nullable("trial")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            description: field_1,
            eligibility: field_2,
            grants: field_3,
            name: field_4,
            trial: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "eligibility", &self.eligibility)?;
        crate::models::codec::put_some(out, "grants", &self.grants)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
