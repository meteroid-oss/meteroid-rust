// this file is @generated
use super::{
    offer_eligibility::OfferEligibility, offer_grant_input::OfferGrantInput,
    offer_trial_patch::OfferTrialPatch,
};

/// A merge patch of a catalog offer: a field left out is unchanged, `null` clears it
/// (`description`, `trial`); `grants` sent replaces them all.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateOffer {
    pub description: Option<Option<String>>,

    pub eligibility: Option<Option<OfferEligibility>>,

    pub grants: Option<Option<Vec<OfferGrantInput>>>,

    pub name: Option<Option<String>>,

    pub trial: Option<Option<OfferTrialPatch>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateOffer {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            eligibility: None,
            grants: None,
            name: None,
            trial: None,
            extra: serde_json::Map::new(),
        }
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
        self.grants = Some(Some(grants.into()));
        self
    }

    /// Sends `grants` as `null`, clearing it.
    #[must_use]
    pub fn clear_grants(mut self) -> Self {
        self.grants = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `trial`.
    #[must_use]
    pub fn trial(mut self, trial: impl Into<OfferTrialPatch>) -> Self {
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

impl crate::models::codec::Decode for UpdateOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("eligibility")?;
        let field_2 = fields.nullable("grants")?;
        let field_3 = fields.nullable("name")?;
        let field_4 = fields.nullable("trial")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            eligibility: field_1,
            grants: field_2,
            name: field_3,
            trial: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "eligibility", &self.eligibility)?;
        crate::models::codec::put_some(out, "grants", &self.grants)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
