// this file is @generated
use super::price_id::PriceId;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAddOnRequest {
    pub description: Option<Option<String>>,

    pub max_instances_per_subscription: Option<Option<i32>>,

    pub name: Option<Option<String>>,

    pub price_id: Option<Option<PriceId>>,

    pub self_serviceable: Option<Option<bool>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateAddOnRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            max_instances_per_subscription: None,
            name: None,
            price_id: None,
            self_serviceable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `max_instances_per_subscription`.
    #[must_use]
    pub fn max_instances_per_subscription(
        mut self,
        max_instances_per_subscription: impl Into<i32>,
    ) -> Self {
        self.max_instances_per_subscription = Some(Some(max_instances_per_subscription.into()));
        self
    }

    /// Sends `max_instances_per_subscription` as `null`, clearing it.
    #[must_use]
    pub fn clear_max_instances_per_subscription(mut self) -> Self {
        self.max_instances_per_subscription = Some(None);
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

    /// Sets `price_id`.
    #[must_use]
    pub fn price_id(mut self, price_id: impl Into<PriceId>) -> Self {
        self.price_id = Some(Some(price_id.into()));
        self
    }

    /// Sends `price_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_price_id(mut self) -> Self {
        self.price_id = Some(None);
        self
    }

    /// Sets `self_serviceable`.
    #[must_use]
    pub fn self_serviceable(mut self, self_serviceable: impl Into<bool>) -> Self {
        self.self_serviceable = Some(Some(self_serviceable.into()));
        self
    }

    /// Sends `self_serviceable` as `null`, clearing it.
    #[must_use]
    pub fn clear_self_serviceable(mut self) -> Self {
        self.self_serviceable = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateAddOnRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("max_instances_per_subscription")?;
        let field_2 = fields.nullable("name")?;
        let field_3 = fields.nullable("price_id")?;
        let field_4 = fields.nullable("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            max_instances_per_subscription: field_1,
            name: field_2,
            price_id: field_3,
            self_serviceable: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateAddOnRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(
            out,
            "max_instances_per_subscription",
            &self.max_instances_per_subscription,
        )?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "price_id", &self.price_id)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateAddOnRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateAddOnRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
