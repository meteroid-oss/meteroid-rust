// this file is @generated

/// An add-on bought with the subscription, or added by an amendment.
#[derive(Clone, Debug, PartialEq)]
pub struct AddOnPurchase {
    /// The add-on, by code or id.
    pub add_on: String,

    /// Instances held, a whole number from 1 to 2147483647; 1 when left out.
    pub quantity: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOnPurchase {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: impl Into<String>) -> Self {
        Self {
            add_on: add_on.into(),
            quantity: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<i32>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }
}

impl crate::models::codec::Decode for AddOnPurchase {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.optional("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            quantity: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOnPurchase {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOnPurchase {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOnPurchase {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
