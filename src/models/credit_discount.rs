// this file is @generated
use super::coupon_credit_scope::CouponCreditScope;

/// Promotional credit added to the customer's credit balance when the subscription the coupon is
/// redeemed on starts. It never discounts an invoice and applies before tax. A customer redeems
/// it at most once, so the coupon cannot be `reusable`. Its code is case-insensitive: it is stored
/// upper-case and redeemed whatever the case.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditDiscount {
    /// Credit added per redemption, in major units (e.g. "25.00").
    pub amount: String,

    /// ISO 4217 code; it must match the currency of the subscription the coupon is redeemed on.
    pub currency: String,

    /// Days the credit stays spendable after redemption, 1 to 3660. Absent: it never expires.
    pub expires_in_days: Option<i32>,

    /// CUSTOMER (default): the credit pays any of the customer's subscriptions. SUBSCRIPTION: the
    /// credit pays only the subscription the code is redeemed on, and ends with it.
    pub scope: Option<CouponCreditScope>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: impl Into<String>, currency: impl Into<String>) -> Self {
        Self {
            amount: amount.into(),
            currency: currency.into(),
            expires_in_days: None,
            scope: None,
            r#type: "CREDIT".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `expires_in_days`.
    #[must_use]
    pub fn expires_in_days(mut self, expires_in_days: impl Into<i32>) -> Self {
        self.expires_in_days = Some(expires_in_days.into());
        self
    }

    /// Sets `scope`.
    #[must_use]
    pub fn scope(mut self, scope: impl Into<CouponCreditScope>) -> Self {
        self.scope = Some(scope.into());
        self
    }
}

impl crate::models::codec::Decode for CreditDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.optional("expires_in_days")?;
        let field_3 = fields.optional("scope")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            currency: field_1,
            expires_in_days: field_2,
            scope: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "expires_in_days", &self.expires_in_days)?;
        crate::models::codec::put_some(out, "scope", &self.scope)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditDiscount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditDiscount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
