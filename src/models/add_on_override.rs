// this file is @generated
use super::{cadence::Cadence, price_model::PriceModel};

/// Another price for an add-on bought: the add-on keeps how it bills its product, and a seat
/// add-on the seats `quantities` sets.
#[derive(Clone, Debug, PartialEq)]
pub struct AddOnOverride {
    /// The cadence of the add-on's catalog price in that currency when left out.
    pub cadence: Option<Cadence>,

    /// Its name on invoices; the add-on's when left out.
    pub name: Option<String>,

    /// Its price, in the subscription's currency and major units.
    pub price: PriceModel,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOnOverride {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(price: impl Into<PriceModel>) -> Self {
        Self {
            cadence: None,
            name: None,
            price: price.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cadence`.
    #[must_use]
    pub fn cadence(mut self, cadence: impl Into<Cadence>) -> Self {
        self.cadence = Some(cadence.into());
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl crate::models::codec::Decode for AddOnOverride {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cadence")?;
        let field_1 = fields.optional("name")?;
        let field_2 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            name: field_1,
            price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOnOverride {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOnOverride {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOnOverride {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
