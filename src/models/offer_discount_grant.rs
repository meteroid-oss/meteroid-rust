// this file is @generated
use super::{
    add_on_ref::AddOnRef, discount_value::DiscountValue, offer_grant_id::OfferGrantId,
    offer_grant_window::OfferGrantWindow,
};

/// A discount on each invoice in its window, on the whole invoice or only on some add-ons' lines.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferDiscountGrant {
    /// Only these add-ons' lines; the whole invoice when empty.
    pub add_ons: Vec<AddOnRef>,

    pub discount: DiscountValue,

    pub id: OfferGrantId,

    /// `discount`: names this variant of `OfferGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferDiscountGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<AddOnRef>,
        discount: impl Into<DiscountValue>,
        id: impl Into<OfferGrantId>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            add_ons,
            discount: discount.into(),
            id: id.into(),
            r#type: "discount".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferDiscountGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("discount")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            discount: field_1,
            id: field_2,
            r#type: field_3,
            window: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferDiscountGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("discount", &self.discount)?;
        out.put("id", &self.id)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferDiscountGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferDiscountGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
