// this file is @generated
use super::{
    add_on_id::AddOnId, entitlement::Entitlement, price_id::PriceId,
    product_fee_type_enum::ProductFeeTypeEnum, product_id::ProductId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AddOn {
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub entitlements: Option<Vec<Entitlement>>,

    pub fee_type: Option<ProductFeeTypeEnum>,

    pub id: AddOnId,

    pub max_instances_per_subscription: Option<i32>,

    pub name: String,

    pub price_id: PriceId,

    pub product_id: ProductId,

    pub self_serviceable: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<AddOnId>,
        name: impl Into<String>,
        price_id: impl Into<PriceId>,
        product_id: impl Into<ProductId>,
        self_serviceable: bool,
    ) -> Self {
        Self {
            archived_at: None,
            created_at,
            description: None,
            entitlements: None,
            fee_type: None,
            id: id.into(),
            max_instances_per_subscription: None,
            name: name.into(),
            price_id: price_id.into(),
            product_id: product_id.into(),
            self_serviceable,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("archived_at")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.optional("description")?;
        let field_3 = fields.optional("entitlements")?;
        let field_4 = fields.optional("fee_type")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.optional("max_instances_per_subscription")?;
        let field_7 = fields.required("name")?;
        let field_8 = fields.required("price_id")?;
        let field_9 = fields.required("product_id")?;
        let field_10 = fields.required("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived_at: field_0,
            created_at: field_1,
            description: field_2,
            entitlements: field_3,
            fee_type: field_4,
            id: field_5,
            max_instances_per_subscription: field_6,
            name: field_7,
            price_id: field_8,
            product_id: field_9,
            self_serviceable: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "fee_type", &self.fee_type)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(
            out,
            "max_instances_per_subscription",
            &self.max_instances_per_subscription,
        )?;
        out.put("name", &self.name)?;
        out.put("price_id", &self.price_id)?;
        out.put("product_id", &self.product_id)?;
        out.put("self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
