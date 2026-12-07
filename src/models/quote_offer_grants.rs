// this file is @generated
use super::{offer_grant::OfferGrant, offer_ref::OfferRef};

/// What a quote's offer gives its subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteOfferGrants {
    /// When they were frozen, as the quote was sent; absent on a draft, which reads the offer as
    /// it stands.
    pub frozen_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Its grants, in the quote's currency.
    pub grants: Vec<OfferGrant>,

    /// The offer given; absent when the plan has no start offer.
    pub offer: Option<OfferRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteOfferGrants {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(grants: Vec<OfferGrant>) -> Self {
        Self {
            frozen_at: None,
            grants,
            offer: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteOfferGrants {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("frozen_at")?;
        let field_1 = fields.required("grants")?;
        let field_2 = fields.optional("offer")?;
        let rest = fields.rest()?;
        Ok(Self {
            frozen_at: field_0,
            grants: field_1,
            offer: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteOfferGrants {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "frozen_at", &self.frozen_at)?;
        out.put("grants", &self.grants)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteOfferGrants {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteOfferGrants {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
