// this file is @generated
use super::{add_on_end_input::AddOnEndInput, offer_grant_window_input::OfferGrantWindowInput};

/// An add-on given free for the window, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferAddOnGrantInput {
    /// The add-on, by code or id.
    pub add_on: String,

    /// `remove` when left out; `keep` stays at its catalog price (`price` is not taken here).
    pub at_end: Option<AddOnEndInput>,

    /// 1 when left out.
    pub quantity: Option<i32>,

    /// `add_on`: names this variant of `OfferGrantInput`.
    pub r#type: String,

    pub window: OfferGrantWindowInput,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferAddOnGrantInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: impl Into<String>, window: OfferGrantWindowInput) -> Self {
        Self {
            add_on: add_on.into(),
            at_end: None,
            quantity: None,
            r#type: "add_on".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `at_end`.
    #[must_use]
    pub fn at_end(mut self, at_end: impl Into<AddOnEndInput>) -> Self {
        self.at_end = Some(at_end.into());
        self
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<i32>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }
}

impl crate::models::codec::Decode for OfferAddOnGrantInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.optional("at_end")?;
        let field_2 = fields.optional("quantity")?;
        let field_3 = fields.required("type")?;
        let field_4 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            at_end: field_1,
            quantity: field_2,
            r#type: field_3,
            window: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferAddOnGrantInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferAddOnGrantInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferAddOnGrantInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
