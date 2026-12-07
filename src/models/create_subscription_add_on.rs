// this file is @generated
use super::add_on_override::AddOnOverride;

/// An add-on bought with a new subscription or quote: at its catalog price, or at its own
/// (`override`).
#[derive(Clone, Debug, PartialEq)]
pub struct CreateSubscriptionAddOn {
    /// The add-on, by code or id.
    pub add_on: String,

    /// Its price for this subscription in place of its catalog price; the catalog price when left
    /// out.
    pub r#override: Option<Option<AddOnOverride>>,

    /// Instances held, a whole number from 1 to 2147483647; 1 when left out.
    pub quantity: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateSubscriptionAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: impl Into<String>) -> Self {
        Self {
            add_on: add_on.into(),
            r#override: None,
            quantity: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `override`.
    #[must_use]
    pub fn r#override(mut self, r#override: impl Into<AddOnOverride>) -> Self {
        self.r#override = Some(Some(r#override.into()));
        self
    }

    /// Sends `override` as `null`, clearing it.
    #[must_use]
    pub fn clear_override(mut self) -> Self {
        self.r#override = Some(None);
        self
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<i32>) -> Self {
        self.quantity = Some(quantity.into());
        self
    }
}

impl crate::models::codec::Decode for CreateSubscriptionAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.nullable("override")?;
        let field_2 = fields.optional("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            r#override: field_1,
            quantity: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateSubscriptionAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "override", &self.r#override)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateSubscriptionAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateSubscriptionAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
