// this file is @generated
use super::{entitlement_product_ref::EntitlementProductRef, feature_id::FeatureId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FeatureRef {
    /// Unique key used to reference this feature in your code. Cannot be changed after creation.
    pub code: String,

    pub id: FeatureId,

    pub name: String,

    pub product: Option<EntitlementProductRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeatureRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, id: impl Into<FeatureId>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            id: id.into(),
            name: name.into(),
            product: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FeatureRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.optional("product")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            id: field_1,
            name: field_2,
            product: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeatureRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeatureRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeatureRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
