// this file is @generated
use super::{cadence::Cadence, price_model::PriceModel};

/// Another price for one charge of the subscription: the charge keeps how it bills its product.
#[derive(Clone, Debug, PartialEq)]
pub struct ChargeOverride {
    /// The charge's cadence when left out.
    pub cadence: Option<Option<Cadence>>,

    /// The charge, by its product's code (or id).
    pub charge: String,

    /// Its name on invoices; unchanged when left out.
    pub name: Option<Option<String>>,

    /// Its price for this subscription, in the subscription's currency and major units.
    pub price: PriceModel,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChargeOverride {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(charge: impl Into<String>, price: impl Into<PriceModel>) -> Self {
        Self {
            cadence: None,
            charge: charge.into(),
            name: None,
            price: price.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cadence`.
    #[must_use]
    pub fn cadence(mut self, cadence: impl Into<Cadence>) -> Self {
        self.cadence = Some(Some(cadence.into()));
        self
    }

    /// Sends `cadence` as `null`, clearing it.
    #[must_use]
    pub fn clear_cadence(mut self) -> Self {
        self.cadence = Some(None);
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
}

impl crate::models::codec::Decode for ChargeOverride {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("cadence")?;
        let field_1 = fields.required("charge")?;
        let field_2 = fields.nullable("name")?;
        let field_3 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            charge: field_1,
            name: field_2,
            price: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChargeOverride {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        out.put("charge", &self.charge)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChargeOverride {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChargeOverride {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
