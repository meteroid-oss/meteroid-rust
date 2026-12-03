// this file is @generated
use super::{
    product_fee_structure::ProductFeeStructure, product_fee_type_enum::ProductFeeTypeEnum,
};

#[derive(Clone, Debug, PartialEq)]
pub struct NewProductRef {
    pub fee_structure: ProductFeeStructure,

    pub fee_type: ProductFeeTypeEnum,

    pub name: String,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl NewProductRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        fee_structure: impl Into<ProductFeeStructure>,
        fee_type: impl Into<ProductFeeTypeEnum>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            fee_structure: fee_structure.into(),
            fee_type: fee_type.into(),
            name: name.into(),
            r#type: "NEW".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for NewProductRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("fee_structure")?;
        let field_1 = fields.required("fee_type")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            fee_structure: field_0,
            fee_type: field_1,
            name: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for NewProductRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("fee_structure", &self.fee_structure)?;
        out.put("fee_type", &self.fee_type)?;
        out.put("name", &self.name)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for NewProductRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for NewProductRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
