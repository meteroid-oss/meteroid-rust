// this file is @generated
use super::add_on_ref::AddOnRef;

/// An add-on the subscription holds.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscribedAddOn {
    /// The add-on held.
    pub add_on: AddOnRef,

    /// Its name on invoices.
    pub name: String,

    /// Instances held, a whole number: the one count v2 reads as an integer.
    pub quantity: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscribedAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: AddOnRef, name: impl Into<String>, quantity: i32) -> Self {
        Self {
            add_on,
            name: name.into(),
            quantity,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscribedAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            name: field_1,
            quantity: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscribedAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("name", &self.name)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscribedAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscribedAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
