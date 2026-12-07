// this file is @generated
use super::{discount_value::DiscountValue, offer_grant_window_input::OfferGrantWindowInput};

/// A discount on each invoice in its window, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferDiscountGrantInput {
    /// Only these add-ons' lines, by code or id; the whole invoice when left out.
    pub add_ons: Option<Vec<String>>,

    pub discount: DiscountValue,

    /// `discount`: names this variant of `OfferGrantInput`.
    pub r#type: String,

    pub window: OfferGrantWindowInput,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferDiscountGrantInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(discount: impl Into<DiscountValue>, window: OfferGrantWindowInput) -> Self {
        Self {
            add_ons: None,
            discount: discount.into(),
            r#type: "discount".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<String>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }
}

impl crate::models::codec::Decode for OfferDiscountGrantInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.required("discount")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            discount: field_1,
            r#type: field_2,
            window: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferDiscountGrantInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        out.put("discount", &self.discount)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferDiscountGrantInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferDiscountGrantInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
