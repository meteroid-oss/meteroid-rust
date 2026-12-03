// this file is @generated
use super::product_fee_structure::ProductFeeStructure;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateProductRequest {
    pub description: Option<Option<String>>,

    /// Ignored: the charges using the product own how it is billed.
    pub fee_structure: Option<Option<ProductFeeStructure>>,

    pub name: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateProductRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            fee_structure: None,
            name: None,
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
}

impl crate::models::codec::Decode for UpdateProductRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("fee_structure")?;
        let field_2 = fields.nullable("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            fee_structure: field_1,
            name: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateProductRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "fee_structure", &self.fee_structure)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateProductRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateProductRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
