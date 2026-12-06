// this file is @generated
use super::{price_id::PriceId, price_model::PriceModel};

/// An add-on over a phase: added at its catalog price, at one amount (`price`), a price of any
/// model (`model`), another catalog price of its product (`price_id`) or `free`, or `removed`.
/// One the phase adds and the next leaves out ends there.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseAddOn {
    /// By its id or its code; responses name it by code.
    pub add_on: String,

    pub free: Option<bool>,

    /// A price of any model, in the subscription's currency and major units: the add-on keeps
    /// how it bills its product.
    pub model: Option<PriceModel>,

    /// Read only.
    pub name: Option<String>,

    /// One amount, in the subscription's currency.
    pub price: Option<rust_decimal::Decimal>,

    /// A catalog price of the add-on's product, in the subscription's currency.
    pub price_id: Option<PriceId>,

    /// Instances held, 1 to 2147483647; 1 when left out.
    pub quantity: Option<i32>,

    pub removed: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: impl Into<String>) -> Self {
        Self {
            add_on: add_on.into(),
            free: None,
            model: None,
            name: None,
            price: None,
            price_id: None,
            quantity: None,
            removed: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `free`.
    #[must_use]
    pub fn free(mut self, free: impl Into<bool>) -> Self {
        self.free = Some(free.into());
        self
    }

    /// Sets `model`.
    #[must_use]
    pub fn model(mut self, model: impl Into<PriceModel>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `price`.
    #[must_use]
    pub fn price(mut self, price: impl Into<rust_decimal::Decimal>) -> Self {
        self.price = Some(price.into());
        self
    }

    /// Sets `price_id`.
    #[must_use]
    pub fn price_id(mut self, price_id: impl Into<PriceId>) -> Self {
        self.price_id = Some(price_id.into());
        self
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<i32>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }

    /// Sets `removed`.
    #[must_use]
    pub fn removed(mut self, removed: impl Into<bool>) -> Self {
        self.removed = Some(removed.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.optional("free")?;
        let field_2 = fields.optional("model")?;
        let field_3 = fields.optional("name")?;
        let field_4 = fields.optional("price")?;
        let field_5 = fields.optional("price_id")?;
        let field_6 = fields.optional("quantity")?;
        let field_7 = fields.optional("removed")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            free: field_1,
            model: field_2,
            name: field_3,
            price: field_4,
            price_id: field_5,
            quantity: field_6,
            removed: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "free", &self.free)?;
        crate::models::codec::put_some(out, "model", &self.model)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "price", &self.price)?;
        crate::models::codec::put_some(out, "price_id", &self.price_id)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "removed", &self.removed)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
