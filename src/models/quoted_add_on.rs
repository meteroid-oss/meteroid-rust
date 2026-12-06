// this file is @generated
use super::{add_on_override::AddOnOverride, add_on_ref::AddOnRef};

/// An add-on the quote sells.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuotedAddOn {
    pub add_on: AddOnRef,

    pub name: String,

    /// Its price when the quote sells it at its own, not one of the add-on's, as a write takes
    /// it; absent at the add-on's price.
    pub r#override: Option<AddOnOverride>,

    pub quantity: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuotedAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: AddOnRef, name: impl Into<String>, quantity: i32) -> Self {
        Self {
            add_on,
            name: name.into(),
            r#override: None,
            quantity,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuotedAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.optional("override")?;
        let field_3 = fields.required("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            name: field_1,
            r#override: field_2,
            quantity: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuotedAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "override", &self.r#override)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuotedAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuotedAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
