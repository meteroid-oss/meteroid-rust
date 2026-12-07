// this file is @generated
use super::product_ref::ProductRef;

/// A product asked for, or a trial of it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RequestedProduct {
    pub id: String,

    pub product: ProductRef,

    pub trial_days: Option<i32>,

    /// `product`: names this variant of `FeatureRequestItem`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RequestedProduct {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>, product: ProductRef) -> Self {
        Self {
            id: id.into(),
            product,
            trial_days: None,
            r#type: "product".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RequestedProduct {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.required("product")?;
        let field_2 = fields.optional("trial_days")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            product: field_1,
            trial_days: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RequestedProduct {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        out.put("product", &self.product)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RequestedProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RequestedProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
