// this file is @generated
use super::{price_entry::PriceEntry, product_ref::ProductRef};

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraComponent {
    pub name: String,

    pub price_entry: PriceEntry,

    pub product_ref: ProductRef,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ExtraComponent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        price_entry: impl Into<PriceEntry>,
        product_ref: impl Into<ProductRef>,
    ) -> Self {
        Self {
            name: name.into(),
            price_entry: price_entry.into(),
            product_ref: product_ref.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ExtraComponent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("name")?;
        let field_1 = fields.required("price_entry")?;
        let field_2 = fields.required("product_ref")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            price_entry: field_1,
            product_ref: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExtraComponent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("name", &self.name)?;
        out.put("price_entry", &self.price_entry)?;
        out.put("product_ref", &self.product_ref)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExtraComponent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExtraComponent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
