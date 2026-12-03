// this file is @generated
use super::{fee::Fee, product_id::ProductId};

#[derive(Clone, Debug, PartialEq)]
pub struct PriceComponentInput {
    pub fee: Fee,

    pub name: String,

    pub product_id: Option<Option<ProductId>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceComponentInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(fee: impl Into<Fee>, name: impl Into<String>) -> Self {
        Self {
            fee: fee.into(),
            name: name.into(),
            product_id: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `product_id`.
    #[must_use]
    pub fn product_id(mut self, product_id: impl Into<ProductId>) -> Self {
        self.product_id = Some(Some(product_id.into()));
        self
    }

    /// Sends `product_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_product_id(mut self) -> Self {
        self.product_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for PriceComponentInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("fee")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.nullable("product_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            fee: field_0,
            name: field_1,
            product_id: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceComponentInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("fee", &self.fee)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceComponentInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceComponentInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
