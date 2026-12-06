// this file is @generated
use super::{
    entitlement::Entitlement, product_family_ref::ProductFamilyRef, product_id::ProductId,
};

/// What is sold. A product has no price of its own: each charge naming it says how it bills.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Product {
    /// Off the catalog for new charges; the charges billing it keep billing it.
    pub archived: bool,

    /// Unique per tenant, immutable; paths and charges take it in place of the id.
    pub code: String,

    /// A color token the dashboard shows it in.
    pub color: Option<String>,

    /// When the product was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What the product is, in the tenant's words.
    pub description: Option<String>,

    /// The default rows of its features, canonical.
    pub entitlements: Vec<Entitlement>,

    /// The product family it is in.
    pub family: ProductFamilyRef,

    /// A lucide icon name the dashboard shows it with.
    pub icon: Option<String>,

    /// The product's id, `prd_…`.
    pub id: ProductId,

    /// What it is called: a charge billing it takes this name unless it has its own.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Product {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        entitlements: Vec<Entitlement>,
        family: ProductFamilyRef,
        id: impl Into<ProductId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            color: None,
            created_at,
            description: None,
            entitlements,
            family,
            icon: None,
            id: id.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Product {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.optional("color")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.required("entitlements")?;
        let field_6 = fields.required("family")?;
        let field_7 = fields.optional("icon")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            color: field_2,
            created_at: field_3,
            description: field_4,
            entitlements: field_5,
            family: field_6,
            icon: field_7,
            id: field_8,
            name: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Product {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "color", &self.color)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("entitlements", &self.entitlements)?;
        out.put("family", &self.family)?;
        crate::models::codec::put_some(out, "icon", &self.icon)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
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
