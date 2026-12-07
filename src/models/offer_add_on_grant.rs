// this file is @generated
use super::{
    add_on_end::AddOnEnd, add_on_ref::AddOnRef, offer_grant_id::OfferGrantId,
    offer_grant_window::OfferGrantWindow,
};

/// An add-on given free for the window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferAddOnGrant {
    pub add_on: AddOnRef,

    pub at_end: AddOnEnd,

    pub id: OfferGrantId,

    pub quantity: i32,

    /// `add_on`: names this variant of `OfferGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferAddOnGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_on: AddOnRef,
        at_end: impl Into<AddOnEnd>,
        id: impl Into<OfferGrantId>,
        quantity: i32,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            add_on,
            at_end: at_end.into(),
            id: id.into(),
            quantity,
            r#type: "add_on".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferAddOnGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("at_end")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            at_end: field_1,
            id: field_2,
            quantity: field_3,
            r#type: field_4,
            window: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferAddOnGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("at_end", &self.at_end)?;
        out.put("id", &self.id)?;
        out.put("quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferAddOnGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferAddOnGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
