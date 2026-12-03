// this file is @generated
use super::{
    add_on_id::AddOnId, event_id::EventId, event_type::EventType, price_id::PriceId,
    product_fee_type_enum::ProductFeeTypeEnum, product_id::ProductId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AddOnEvent {
    pub add_on_id: AddOnId,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub fee_type: Option<ProductFeeTypeEnum>,

    pub max_instances_per_subscription: Option<i32>,

    pub name: String,

    pub price_id: PriceId,

    pub product_id: ProductId,

    pub self_serviceable: bool,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOnEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_on_id: impl Into<AddOnId>,
        created_at: chrono::DateTime<chrono::Utc>,
        name: impl Into<String>,
        price_id: impl Into<PriceId>,
        product_id: impl Into<ProductId>,
        self_serviceable: bool,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            add_on_id: add_on_id.into(),
            created_at,
            description: None,
            fee_type: None,
            max_instances_per_subscription: None,
            name: name.into(),
            price_id: price_id.into(),
            product_id: product_id.into(),
            self_serviceable,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AddOnEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on_id")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.optional("description")?;
        let field_3 = fields.optional("fee_type")?;
        let field_4 = fields.optional("max_instances_per_subscription")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.required("price_id")?;
        let field_7 = fields.required("product_id")?;
        let field_8 = fields.required("self_serviceable")?;
        let field_9 = fields.required("id")?;
        let field_10 = fields.required("timestamp")?;
        let field_11 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on_id: field_0,
            created_at: field_1,
            description: field_2,
            fee_type: field_3,
            max_instances_per_subscription: field_4,
            name: field_5,
            price_id: field_6,
            product_id: field_7,
            self_serviceable: field_8,
            id: field_9,
            timestamp: field_10,
            r#type: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOnEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on_id", &self.add_on_id)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_type", &self.fee_type)?;
        crate::models::codec::put_some(
            out,
            "max_instances_per_subscription",
            &self.max_instances_per_subscription,
        )?;
        out.put("name", &self.name)?;
        out.put("price_id", &self.price_id)?;
        out.put("product_id", &self.product_id)?;
        out.put("self_serviceable", &self.self_serviceable)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOnEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOnEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
