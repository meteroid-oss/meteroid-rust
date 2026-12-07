// this file is @generated
use super::{
    offer_eligibility::OfferEligibility, offer_grant_input::OfferGrantInput,
    offer_trial_input::OfferTrialInput,
};

/// The plan's own start offer, written: each of `trial`, `grants` and `eligibility` left out is
/// kept as it is (an eligibility alone keeps the grants and their ids). With neither a trial nor
/// a grant once written, the plan has no start offer. Shared with other plans, it is copied to
/// this one.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanOwnOffer {
    /// Whom it is given once; `product_family` for a new start offer.
    pub eligibility: Option<Option<OfferEligibility>>,

    /// Replaces its grants, 50 at most; `[]` removes them.
    pub grants: Option<Option<Vec<OfferGrantInput>>>,

    /// Its trial; `null` removes it.
    pub trial: Option<Option<OfferTrialInput>>,

    /// `own`: names this variant of `PlanOfferInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanOwnOffer {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            eligibility: None,
            grants: None,
            trial: None,
            r#type: "own".into(),
            extra: serde_json::Map::new(),
        }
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

impl crate::models::codec::Decode for PlanOwnOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("eligibility")?;
        let field_1 = fields.nullable("grants")?;
        let field_2 = fields.nullable("trial")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            eligibility: field_0,
            grants: field_1,
            trial: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanOwnOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "eligibility", &self.eligibility)?;
        crate::models::codec::put_some(out, "grants", &self.grants)?;
        crate::models::codec::put_some(out, "trial", &self.trial)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanOwnOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanOwnOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `own`.
impl Default for PlanOwnOffer {
    fn default() -> Self {
        Self {
            eligibility: Default::default(),
            grants: Default::default(),
            trial: Default::default(),
            r#type: "own".into(),
            extra: serde_json::Map::new(),
        }
    }
}
