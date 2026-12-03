// this file is @generated
use super::{auto_top_up_method::AutoTopUpMethod, auto_top_up_status::AutoTopUpStatus};

/// Automatic top-up of the credit that applies to ALL charges: it charges the customer's payment
/// method when the balance falls below `threshold`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUp {
    /// FIXED only: credit bought each time, in minor units of the wallet.
    pub amount: Option<i64>,

    /// When an operator attested that the customer agreed to automatic charges on exactly these
    /// terms. Absent when the customer confirmed them in their portal, or the terms changed since.
    pub customer_consent_attested_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Most charged in a rolling day, tax included. For a credit unit wallet caps are money, in
    /// minor units of the customer's currency.
    pub daily_cap: Option<i64>,

    /// Why the last charge failed; may carry payment provider detail.
    pub last_error: Option<String>,

    /// The last charge that succeeded.
    pub last_succeeded_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Largest single charge, in the same money as `minimum`.
    pub maximum: Option<i64>,

    /// FIXED buys `amount` each time; TO_TARGET buys back up to `target`.
    pub method: AutoTopUpMethod,

    /// Smallest single charge. For a credit unit wallet it is money (the price before tax, in
    /// minor units of the customer's currency), like the caps; the threshold, amount and target
    /// are credits.
    pub minimum: Option<i64>,

    /// Most charged in a calendar month (UTC), tax included.
    pub monthly_cap: Option<i64>,

    /// Absent charges the customer's default payment method.
    pub payment_method_id: Option<String>,

    /// ACTIVE, DISABLED (terms kept) or SUSPENDED after repeated failed charges.
    pub status: AutoTopUpStatus,

    /// Set while SUSPENDED: since when.
    pub suspended_at: Option<chrono::DateTime<chrono::Utc>>,

    /// TO_TARGET only: the balance a top-up brings the wallet back to, in minor units.
    pub target: Option<i64>,

    /// Tops up once the balance is at or below this, in minor units of the wallet.
    pub threshold: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUp {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        method: impl Into<AutoTopUpMethod>,
        status: impl Into<AutoTopUpStatus>,
        threshold: i64,
    ) -> Self {
        Self {
            amount: None,
            customer_consent_attested_at: None,
            daily_cap: None,
            last_error: None,
            last_succeeded_at: None,
            maximum: None,
            method: method.into(),
            minimum: None,
            monthly_cap: None,
            payment_method_id: None,
            status: status.into(),
            suspended_at: None,
            target: None,
            threshold,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("amount")?;
        let field_1 = fields.optional("customer_consent_attested_at")?;
        let field_2 = fields.optional("daily_cap")?;
        let field_3 = fields.optional("last_error")?;
        let field_4 = fields.optional("last_succeeded_at")?;
        let field_5 = fields.optional("maximum")?;
        let field_6 = fields.required("method")?;
        let field_7 = fields.optional("minimum")?;
        let field_8 = fields.optional("monthly_cap")?;
        let field_9 = fields.optional("payment_method_id")?;
        let field_10 = fields.required("status")?;
        let field_11 = fields.optional("suspended_at")?;
        let field_12 = fields.optional("target")?;
        let field_13 = fields.required("threshold")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            customer_consent_attested_at: field_1,
            daily_cap: field_2,
            last_error: field_3,
            last_succeeded_at: field_4,
            maximum: field_5,
            method: field_6,
            minimum: field_7,
            monthly_cap: field_8,
            payment_method_id: field_9,
            status: field_10,
            suspended_at: field_11,
            target: field_12,
            threshold: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amount", &self.amount)?;
        crate::models::codec::put_some(
            out,
            "customer_consent_attested_at",
            &self.customer_consent_attested_at,
        )?;
        crate::models::codec::put_some(out, "daily_cap", &self.daily_cap)?;
        crate::models::codec::put_some(out, "last_error", &self.last_error)?;
        crate::models::codec::put_some(out, "last_succeeded_at", &self.last_succeeded_at)?;
        crate::models::codec::put_some(out, "maximum", &self.maximum)?;
        out.put("method", &self.method)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "monthly_cap", &self.monthly_cap)?;
        out.put("payment_method_id", &self.payment_method_id)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "suspended_at", &self.suspended_at)?;
        crate::models::codec::put_some(out, "target", &self.target)?;
        out.put("threshold", &self.threshold)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
