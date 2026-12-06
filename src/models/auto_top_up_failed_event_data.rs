// this file is @generated
use super::{customer_ref::CustomerRef, wallet::Wallet};

/// An automatic top-up's charge failed (`wallet.auto_top_up_failed`), or failed often enough to
/// suspend it (`wallet.auto_top_up_suspended`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpFailedEventData {
    /// The credit the charge would have bought, in minor units of the wallet.
    pub amount: i64,

    pub consecutive_failures: i32,

    /// The wallet's currency, or its credit unit's code.
    pub currency: String,

    pub customer: CustomerRef,

    pub error: String,

    pub suspended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The wallet, with its automatic top-up, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpFailedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        consecutive_failures: i32,
        currency: impl Into<String>,
        customer: CustomerRef,
        error: impl Into<String>,
        wallet: Wallet,
    ) -> Self {
        Self {
            amount,
            consecutive_failures,
            currency: currency.into(),
            customer,
            error: error.into(),
            suspended_at: None,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUpFailedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("consecutive_failures")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer")?;
        let field_4 = fields.required("error")?;
        let field_5 = fields.optional("suspended_at")?;
        let field_6 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            consecutive_failures: field_1,
            currency: field_2,
            customer: field_3,
            error: field_4,
            suspended_at: field_5,
            wallet: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpFailedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("consecutive_failures", &self.consecutive_failures)?;
        out.put("currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        out.put("error", &self.error)?;
        crate::models::codec::put_some(out, "suspended_at", &self.suspended_at)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpFailedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpFailedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
