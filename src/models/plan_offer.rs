// this file is @generated
use super::{
    offer_eligibility::OfferEligibility, offer_grant::OfferGrant, offer_id::OfferId,
    offer_trial::OfferTrial,
};

/// A plan's start offer: what a subscription created on the plan is given unless it asks
/// another offer or none, once per what `eligibility` says (R-188). It reads at
/// `GET /offers/{id}` too.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanOffer {
    /// A catalog offer the plan names; false for the plan's own.
    pub catalog: bool,

    /// Its code: a catalog offer's names it in `offer`.
    pub code: String,

    pub eligibility: OfferEligibility,

    /// What it gives beside its trial.
    pub grants: Vec<OfferGrant>,

    /// The offer's id.
    pub id: OfferId,

    /// Its name.
    pub name: String,

    /// Its trial; null when it gives none.
    pub trial: Option<OfferTrial>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        catalog: bool,
        code: impl Into<String>,
        eligibility: OfferEligibility,
        grants: Vec<OfferGrant>,
        id: impl Into<OfferId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            catalog,
            code: code.into(),
            eligibility,
            grants,
            id: id.into(),
            name: name.into(),
            trial: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("catalog")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("eligibility")?;
        let field_3 = fields.required("grants")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.optional("trial")?;
        let rest = fields.rest()?;
        Ok(Self {
            catalog: field_0,
            code: field_1,
            eligibility: field_2,
            grants: field_3,
            id: field_4,
            name: field_5,
            trial: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("catalog", &self.catalog)?;
        out.put("code", &self.code)?;
        out.put("eligibility", &self.eligibility)?;
        out.put("grants", &self.grants)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("trial", &self.trial)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
