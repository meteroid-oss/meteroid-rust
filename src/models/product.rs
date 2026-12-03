// this file is @generated
use super::{
    product_family_id::ProductFamilyId, product_fee_structure::ProductFeeStructure,
    product_fee_type_enum::ProductFeeTypeEnum, product_id::ProductId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Product {
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    pub catalog: bool,

    /// The color token of its icon.
    pub color: Option<String>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub description: Option<String>,

    pub fee_structure: Option<ProductFeeStructure>,

    /// How the product's charges bill it, when they all bill it one way; else the structure it
    /// was created with (or had before charges owned theirs); absent otherwise.
    pub fee_type: Option<ProductFeeTypeEnum>,

    /// The icon the dashboard draws the product with, a lucide name.
    pub icon: Option<String>,

    pub id: ProductId,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Product {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        catalog: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ProductId>,
        name: impl Into<String>,
        product_family_id: impl Into<ProductFamilyId>,
    ) -> Self {
        Self {
            archived_at: None,
            catalog,
            color: None,
            created_at,
            description: None,
            fee_structure: None,
            fee_type: None,
            icon: None,
            id: id.into(),
            name: name.into(),
            product_family_id: product_family_id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Product {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("archived_at")?;
        let field_1 = fields.required("catalog")?;
        let field_2 = fields.optional("color")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.optional("fee_structure")?;
        let field_6 = fields.optional("fee_type")?;
        let field_7 = fields.optional("icon")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.required("product_family_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived_at: field_0,
            catalog: field_1,
            color: field_2,
            created_at: field_3,
            description: field_4,
            fee_structure: field_5,
            fee_type: field_6,
            icon: field_7,
            id: field_8,
            name: field_9,
            product_family_id: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Product {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        out.put("catalog", &self.catalog)?;
        crate::models::codec::put_some(out, "color", &self.color)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_structure", &self.fee_structure)?;
        crate::models::codec::put_some(out, "fee_type", &self.fee_type)?;
        crate::models::codec::put_some(out, "icon", &self.icon)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("product_family_id", &self.product_family_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Product {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Product {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
