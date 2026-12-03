// this file is @generated
use super::{product_family_id::ProductFamilyId, product_fee_structure::ProductFeeStructure};

#[derive(Clone, Debug, PartialEq)]
pub struct CreateProductRequest {
    pub catalog: Option<bool>,

    pub description: Option<Option<String>>,

    /// Kept and shown back while the product's charges don't bill it one way; billing reads the
    /// charges' own structure.
    pub fee_structure: Option<ProductFeeStructure>,

    pub name: String,

    pub product_family_id: ProductFamilyId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateProductRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>, product_family_id: impl Into<ProductFamilyId>) -> Self {
        Self {
            catalog: None,
            description: None,
            fee_structure: None,
            name: name.into(),
            product_family_id: product_family_id.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `catalog`.
    #[must_use]
    pub fn catalog(mut self, catalog: impl Into<bool>) -> Self {
        self.catalog = Some(catalog.into());
        self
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
        self.fee_structure = Some(fee_structure.into());
        self
    }
}

impl crate::models::codec::Decode for CreateProductRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("catalog")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.optional("fee_structure")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("product_family_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            catalog: field_0,
            description: field_1,
            fee_structure: field_2,
            name: field_3,
            product_family_id: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateProductRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "catalog", &self.catalog)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_structure", &self.fee_structure)?;
        out.put("name", &self.name)?;
        out.put("product_family_id", &self.product_family_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateProductRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateProductRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
