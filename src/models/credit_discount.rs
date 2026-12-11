// this file is @generated
use super::credit_scope::CreditScope;

/// Credit added to the customer's balance when the subscription it is redeemed on starts; never
/// an invoice discount. Redeemed once per customer, its code matched whatever the case.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditDiscount {
    /// Positive, in the major unit of `currency`.
    pub amount_decimal: rust_decimal::Decimal,

    /// The amount in other currencies, by ISO 4217 code: a subscription in a currency with no amount is not given it.
    pub amounts_decimal: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// The currency of the subscriptions that may redeem it.
    pub currency: String,

    /// Days the credit stays spendable, 1 to 3660; none: it never expires.
    pub expires_in_days: Option<i32>,

    /// `customer` when left out.
    pub scope: Option<CreditScope>,

    /// `credit`: names this variant of `CouponDiscount`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_decimal: rust_decimal::Decimal, currency: impl Into<String>) -> Self {
        Self {
            amount_decimal,
            amounts_decimal: None,
            currency: currency.into(),
            expires_in_days: None,
            scope: None,
            r#type: "credit".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `amounts_decimal`.
    #[must_use]
    pub fn amounts_decimal(
        mut self,
        amounts_decimal: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.amounts_decimal = Some(amounts_decimal.into());
        self
    }

    /// Sets `expires_in_days`.
    #[must_use]
    pub fn expires_in_days(mut self, expires_in_days: impl Into<i32>) -> Self {
        self.expires_in_days = Some(expires_in_days.into());
        self
    }

    /// Sets `scope`.
    #[must_use]
    pub fn scope(mut self, scope: impl Into<CreditScope>) -> Self {
        self.scope = Some(scope.into());
        self
    }
}

impl crate::models::codec::Decode for CreditDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("amounts_decimal")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.optional("expires_in_days")?;
        let field_4 = fields.optional("scope")?;
        let field_5 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            amounts_decimal: field_1,
            currency: field_2,
            expires_in_days: field_3,
            scope: field_4,
            r#type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "amounts_decimal", &self.amounts_decimal)?;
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
