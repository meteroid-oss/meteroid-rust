// this file is @generated
use super::{customer_ref::CustomerRef, wallet::Wallet};

/// A wallet's balance (credit on account net of usage not invoiced yet) fell below one of its
/// low-balance thresholds. Amounts in minor units of the wallet.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletBalanceLowEventData {
    /// The balance that crossed the threshold.
    pub balance: i64,

    pub customer: CustomerRef,

    /// The balance any subscription can use, when only part of `balance` is.
    pub shared_balance: Option<i64>,

    pub threshold: i64,

    /// The wallet, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletBalanceLowEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(balance: i64, customer: CustomerRef, threshold: i64, wallet: Wallet) -> Self {
        Self {
            balance,
            customer,
            shared_balance: None,
            threshold,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletBalanceLowEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("balance")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.optional("shared_balance")?;
        let field_3 = fields.required("threshold")?;
        let field_4 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            balance: field_0,
            customer: field_1,
            shared_balance: field_2,
            threshold: field_3,
            wallet: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletBalanceLowEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("balance", &self.balance)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "shared_balance", &self.shared_balance)?;
        out.put("threshold", &self.threshold)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletBalanceLowEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletBalanceLowEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
