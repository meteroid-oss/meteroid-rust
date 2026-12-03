// this file is @generated
use super::address::Address;

#[derive(Clone, Debug, PartialEq)]
pub struct ShippingAddress {
    pub address: Option<Address>,

    pub same_as_billing: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ShippingAddress {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(same_as_billing: bool) -> Self {
        Self {
            address: None,
            same_as_billing,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `address`.
    #[must_use]
    pub fn address(mut self, address: impl Into<Address>) -> Self {
        self.address = Some(address.into());
        self
    }
}

impl crate::models::codec::Decode for ShippingAddress {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("address")?;
        let field_1 = fields.required("same_as_billing")?;
        let rest = fields.rest()?;
        Ok(Self {
            address: field_0,
            same_as_billing: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ShippingAddress {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "address", &self.address)?;
        out.put("same_as_billing", &self.same_as_billing)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ShippingAddress {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ShippingAddress {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
