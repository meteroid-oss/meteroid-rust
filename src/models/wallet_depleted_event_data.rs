// this file is @generated
use super::{customer_ref::CustomerRef, wallet::Wallet};

/// A wallet's balance reached zero.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletDepletedEventData {
    pub customer: CustomerRef,

    /// The wallet, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletDepletedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: CustomerRef, wallet: Wallet) -> Self {
        Self {
            customer,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletDepletedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer")?;
        let field_1 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            wallet: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletDepletedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer", &self.customer)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletDepletedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletDepletedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
