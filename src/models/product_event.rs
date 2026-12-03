// this file is @generated
use super::{
    event_id::EventId, event_type::EventType, product_family_id::ProductFamilyId,
    product_fee_type_enum::ProductFeeTypeEnum, product_id::ProductId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProductEvent {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    /// As REST v1 shows the product: its charges' fee type when they bill it one way, else the
    /// one it kept; unset otherwise.
    pub fee_type: Option<ProductFeeTypeEnum>,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    pub product_id: ProductId,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ProductEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        name: impl Into<String>,
        product_family_id: impl Into<ProductFamilyId>,
        product_id: impl Into<ProductId>,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            created_at,
            description: None,
            fee_type: None,
            name: name.into(),
            product_family_id: product_family_id.into(),
            product_id: product_id.into(),
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ProductEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.optional("description")?;
        let field_2 = fields.optional("fee_type")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("product_family_id")?;
        let field_5 = fields.required("product_id")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("timestamp")?;
        let field_8 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            description: field_1,
            fee_type: field_2,
            name: field_3,
            product_family_id: field_4,
            product_id: field_5,
            id: field_6,
            timestamp: field_7,
            r#type: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ProductEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_type", &self.fee_type)?;
        out.put("name", &self.name)?;
        out.put("product_family_id", &self.product_family_id)?;
        out.put("product_id", &self.product_id)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ProductEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ProductEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
