// this file is @generated
use super::{price_id::PriceId, product_fee_structure::ProductFeeStructure, product_id::ProductId};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateAddOnRequest {
    pub description: Option<Option<String>>,

    /// How the add-on bills its product. When absent, as the charges its price or product is
    /// linked to bill it, else as its pricing tells (a rate, a one-time fee, a credit pack, seats
    /// of the quantity the product names); required when that stays ambiguous. An add-on
    /// charging per seat has one instance at most.
    pub fee_structure: Option<Option<ProductFeeStructure>>,

    pub max_instances_per_subscription: Option<Option<i32>>,

    pub name: String,

    pub price_id: PriceId,

    pub product_id: ProductId,

    pub self_serviceable: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateAddOnRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        price_id: impl Into<PriceId>,
        product_id: impl Into<ProductId>,
    ) -> Self {
        Self {
            description: None,
            fee_structure: None,
            max_instances_per_subscription: None,
            name: name.into(),
            price_id: price_id.into(),
            product_id: product_id.into(),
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

    /// Sets `fee_structure`.
    #[must_use]
    pub fn fee_structure(mut self, fee_structure: impl Into<ProductFeeStructure>) -> Self {
        self.fee_structure = Some(Some(fee_structure.into()));
        self
    }

    /// Sends `fee_structure` as `null`, clearing it.
    #[must_use]
    pub fn clear_fee_structure(mut self) -> Self {
        self.fee_structure = Some(None);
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

    /// Sets `self_serviceable`.
    #[must_use]
    pub fn self_serviceable(mut self, self_serviceable: impl Into<bool>) -> Self {
        self.self_serviceable = Some(self_serviceable.into());
        self
    }
}

impl crate::models::codec::Decode for CreateAddOnRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("fee_structure")?;
        let field_2 = fields.nullable("max_instances_per_subscription")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("price_id")?;
        let field_5 = fields.required("product_id")?;
        let field_6 = fields.optional("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            fee_structure: field_1,
            max_instances_per_subscription: field_2,
            name: field_3,
            price_id: field_4,
            product_id: field_5,
            self_serviceable: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateAddOnRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_structure", &self.fee_structure)?;
        crate::models::codec::put_some(
            out,
            "max_instances_per_subscription",
            &self.max_instances_per_subscription,
        )?;
        out.put("name", &self.name)?;
        out.put("price_id", &self.price_id)?;
        out.put("product_id", &self.product_id)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateAddOnRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateAddOnRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
