// this file is @generated
use super::wallet::Wallet;

/// Every wallet of the customer, one per currency or credit unit: a list never paged.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletList {
    /// The wallets, the customer's own currency first.
    pub data: Vec<Wallet>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletList {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<Wallet>) -> Self {
        Self {
            data,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletList {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletList {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletList {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletList {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
