// this file is @generated
use super::product_family_id::ProductFamilyId;

/// A product line the catalog is sorted in, with its pricing page. Products, plans and metrics
/// are each in one family.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ProductFamily {
    /// Takes no new product, plan or metric; what is in it keeps selling.
    pub archived: bool,

    /// Unique per tenant, immutable; paths take it in place of the id.
    pub code: String,

    /// When the family was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The family's id.
    pub id: ProductFamilyId,

    /// 1 to 255 characters.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ProductFamily {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ProductFamilyId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            created_at,
            id: id.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ProductFamily {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            created_at: field_2,
            id: field_3,
            name: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ProductFamily {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ProductFamily {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ProductFamily {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
