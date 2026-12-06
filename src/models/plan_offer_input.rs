// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{plan_catalog_offer::PlanCatalogOffer, plan_own_offer::PlanOwnOffer};
use crate::models::codec;

/// A plan's start offer written: its own, or a catalog offer.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PlanOfferInput {
    Own(Box<PlanOwnOffer>),
    Catalog(PlanCatalogOffer),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PlanOfferInput {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::Own(_) => Some("own"),
            Self::Catalog(_) => Some("catalog"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PlanOwnOffer> for PlanOfferInput {
    fn from(value: PlanOwnOffer) -> Self {
        Self::Own(Box::new(value))
    }
}

impl From<PlanCatalogOffer> for PlanOfferInput {
    fn from(value: PlanCatalogOffer) -> Self {
        Self::Catalog(value)
    }
}

impl Serialize for PlanOfferInput {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Own(value) => codec::internally_tagged(serializer, "type", "own", value),
            Self::Catalog(value) => codec::internally_tagged(serializer, "type", "catalog", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for PlanOfferInput {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "own" => Self::Own(codec::from_value(value)?),
            "catalog" => Self::Catalog(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
