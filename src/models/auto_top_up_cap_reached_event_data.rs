// this file is @generated
use super::{customer_ref::CustomerRef, wallet::Wallet};

/// A spending cap held back an automatic top-up. Amounts in minor units of `currency`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpCapReachedEventData {
    pub attempted_amount: i64,

    pub cap: i64,

    /// The money the cap counts (ISO 4217): the customer's currency for a credit unit wallet.
    pub currency: String,

    pub customer: CustomerRef,

    /// The cap's period: `daily` or `monthly`.
    pub period: String,

    pub period_end: chrono::DateTime<chrono::Utc>,

    pub period_start: chrono::DateTime<chrono::Utc>,

    /// The wallet, with its automatic top-up, as `GET /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpCapReachedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        attempted_amount: i64,
        cap: i64,
        currency: impl Into<String>,
        customer: CustomerRef,
        period: impl Into<String>,
        period_end: chrono::DateTime<chrono::Utc>,
        period_start: chrono::DateTime<chrono::Utc>,
        wallet: Wallet,
    ) -> Self {
        Self {
            attempted_amount,
            cap,
            currency: currency.into(),
            customer,
            period: period.into(),
            period_end,
            period_start,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUpCapReachedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attempted_amount")?;
        let field_1 = fields.required("cap")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("customer")?;
        let field_4 = fields.required("period")?;
        let field_5 = fields.required("period_end")?;
        let field_6 = fields.required("period_start")?;
        let field_7 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            attempted_amount: field_0,
            cap: field_1,
            currency: field_2,
            customer: field_3,
            period: field_4,
            period_end: field_5,
            period_start: field_6,
            wallet: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpCapReachedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("attempted_amount", &self.attempted_amount)?;
        out.put("cap", &self.cap)?;
        out.put("currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        out.put("period", &self.period)?;
        out.put("period_end", &self.period_end)?;
        out.put("period_start", &self.period_start)?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpCapReachedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpCapReachedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
