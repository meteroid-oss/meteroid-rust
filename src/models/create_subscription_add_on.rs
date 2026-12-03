// this file is @generated
use super::{
    add_on_id::AddOnId, subscription_add_on_customization::SubscriptionAddOnCustomization,
};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateSubscriptionAddOn {
    pub add_on_id: AddOnId,

    pub customization: Option<Option<SubscriptionAddOnCustomization>>,

    pub quantity: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateSubscriptionAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on_id: impl Into<AddOnId>) -> Self {
        Self {
            add_on_id: add_on_id.into(),
            customization: None,
            quantity: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `customization`.
    #[must_use]
    pub fn customization(
        mut self,
        customization: impl Into<SubscriptionAddOnCustomization>,
    ) -> Self {
        self.customization = Some(Some(customization.into()));
        self
    }

    /// Sends `customization` as `null`, clearing it.
    #[must_use]
    pub fn clear_customization(mut self) -> Self {
        self.customization = Some(None);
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
        let field_0 = fields.required("add_on_id")?;
        let field_1 = fields.nullable("customization")?;
        let field_2 = fields.optional("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on_id: field_0,
            customization: field_1,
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
        out.put("add_on_id", &self.add_on_id)?;
        crate::models::codec::put_some(out, "customization", &self.customization)?;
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
