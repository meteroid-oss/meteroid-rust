// this file is @generated
use super::{add_on_id::AddOnId, price_id::PriceId};

#[derive(Clone, Debug, PartialEq)]
pub struct PlanAddOnInput {
    pub add_on_id: AddOnId,

    pub max_instances: Option<Option<i32>>,

    pub price_id: Option<Option<PriceId>>,

    pub self_serviceable: Option<Option<bool>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanAddOnInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on_id: impl Into<AddOnId>) -> Self {
        Self {
            add_on_id: add_on_id.into(),
            max_instances: None,
            price_id: None,
            self_serviceable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max_instances`.
    #[must_use]
    pub fn max_instances(mut self, max_instances: impl Into<i32>) -> Self {
        self.max_instances = Some(Some(max_instances.into()));
        self
    }

    /// Sends `max_instances` as `null`, clearing it.
    #[must_use]
    pub fn clear_max_instances(mut self) -> Self {
        self.max_instances = Some(None);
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

impl crate::models::codec::Decode for PlanAddOnInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on_id")?;
        let field_1 = fields.nullable("max_instances")?;
        let field_2 = fields.nullable("price_id")?;
        let field_3 = fields.nullable("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on_id: field_0,
            max_instances: field_1,
            price_id: field_2,
            self_serviceable: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanAddOnInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on_id", &self.add_on_id)?;
        crate::models::codec::put_some(out, "max_instances", &self.max_instances)?;
        crate::models::codec::put_some(out, "price_id", &self.price_id)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanAddOnInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanAddOnInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
