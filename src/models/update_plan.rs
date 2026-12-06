// this file is @generated
use super::{listing_patch::ListingPatch, plan_offer_input::PlanOfferInput};

/// A merge patch of the live fields; versions are written through the draft, the status by
/// `…/archive` and `…/unarchive`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdatePlan {
    /// 4,096 characters at most; `null` clears it.
    pub description: Option<Option<String>>,

    /// Merged field by field into the plan's listing.
    pub listing: Option<Option<ListingPatch>>,

    /// 1 to 255 characters; it cannot be cleared.
    pub name: Option<Option<String>>,

    /// Its start offer, on every version at once: its own (`own`, what is left out kept), a
    /// catalog offer (`catalog`); `null` removes it.
    pub offer: Option<Option<PlanOfferInput>>,

    /// The resource type its subscriptions are for, by code or id; `null`: the customer. A plan
    /// sold for a type carries no rows across all resources.
    pub sold_for: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdatePlan {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            listing: None,
            name: None,
            offer: None,
            sold_for: None,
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

    /// Sets `listing`.
    #[must_use]
    pub fn listing(mut self, listing: impl Into<ListingPatch>) -> Self {
        self.listing = Some(Some(listing.into()));
        self
    }

    /// Sends `listing` as `null`, clearing it.
    #[must_use]
    pub fn clear_listing(mut self) -> Self {
        self.listing = Some(None);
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

    /// Sets `offer`.
    #[must_use]
    pub fn offer(mut self, offer: impl Into<PlanOfferInput>) -> Self {
        self.offer = Some(Some(offer.into()));
        self
    }

    /// Sends `offer` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer(mut self) -> Self {
        self.offer = Some(None);
        self
    }

    /// Sets `sold_for`.
    #[must_use]
    pub fn sold_for(mut self, sold_for: impl Into<String>) -> Self {
        self.sold_for = Some(Some(sold_for.into()));
        self
    }

    /// Sends `sold_for` as `null`, clearing it.
    #[must_use]
    pub fn clear_sold_for(mut self) -> Self {
        self.sold_for = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdatePlan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("listing")?;
        let field_2 = fields.nullable("name")?;
        let field_3 = fields.nullable("offer")?;
        let field_4 = fields.nullable("sold_for")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            listing: field_1,
            name: field_2,
            offer: field_3,
            sold_for: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdatePlan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "listing", &self.listing)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "sold_for", &self.sold_for)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdatePlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdatePlan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
