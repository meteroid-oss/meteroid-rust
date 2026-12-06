// this file is @generated
use super::{
    offer_eligibility::OfferEligibility, offer_grant::OfferGrant, offer_id::OfferId,
    offer_trial::OfferTrial, offer_used_by::OfferUsedBy,
};

/// An offer: what a subscription is given beside its plan, a trial, grants or both. Its edits
/// reach the subscriptions given it later; those given it keep what they were given.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Offer {
    pub archived: bool,

    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// A catalog offer, listed and named by its code or id; `false`: a plan's own start offer, or
    /// a discount coupon's, edited on its plan or coupon.
    pub catalog: bool,

    /// Unique per tenant, immutable; paths and every body naming an offer take it in place of
    /// the id.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub eligibility: OfferEligibility,

    /// In the order they were written.
    pub grants: Vec<OfferGrant>,

    pub id: OfferId,

    pub name: String,

    /// `null`: it gives its grants only.
    pub trial: Option<OfferTrial>,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    pub used_by: OfferUsedBy,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Offer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        catalog: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        eligibility: OfferEligibility,
        grants: Vec<OfferGrant>,
        id: impl Into<OfferId>,
        name: impl Into<String>,
        updated_at: chrono::DateTime<chrono::Utc>,
        used_by: OfferUsedBy,
    ) -> Self {
        Self {
            archived,
            archived_at: None,
            catalog,
            code: code.into(),
            created_at,
            description: None,
            eligibility,
            grants,
            id: id.into(),
            name: name.into(),
            trial: None,
            updated_at,
            used_by,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Offer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.optional("archived_at")?;
        let field_2 = fields.required("catalog")?;
        let field_3 = fields.required("code")?;
        let field_4 = fields.required("created_at")?;
        let field_5 = fields.optional("description")?;
        let field_6 = fields.required("eligibility")?;
        let field_7 = fields.required("grants")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.optional("trial")?;
        let field_11 = fields.required("updated_at")?;
        let field_12 = fields.required("used_by")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            archived_at: field_1,
            catalog: field_2,
            code: field_3,
            created_at: field_4,
            description: field_5,
            eligibility: field_6,
            grants: field_7,
            id: field_8,
            name: field_9,
            trial: field_10,
            updated_at: field_11,
            used_by: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Offer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("archived_at", &self.archived_at)?;
        out.put("catalog", &self.catalog)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("description", &self.description)?;
        out.put("eligibility", &self.eligibility)?;
        out.put("grants", &self.grants)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("trial", &self.trial)?;
        out.put("updated_at", &self.updated_at)?;
        out.put("used_by", &self.used_by)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Offer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Offer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
