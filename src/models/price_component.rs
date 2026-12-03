// this file is @generated
use super::{fee::Fee, price_component_id::PriceComponentId, product_id::ProductId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PriceComponent {
    pub fee: Option<Fee>,

    pub id: PriceComponentId,

    pub name: String,

    pub product_id: Option<ProductId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceComponent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<PriceComponentId>, name: impl Into<String>) -> Self {
        Self {
            fee: None,
            id: id.into(),
            name: name.into(),
            product_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceComponent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("fee")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.optional("product_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            fee: field_0,
            id: field_1,
            name: field_2,
            product_id: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceComponent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "fee", &self.fee)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceComponent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceComponent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
