// this file is @generated
use super::credit_unit_ref::CreditUnitRef;

/// Whether a customer may keep consuming what their prepaid credit pays for.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletCheck {
    /// False only once the credit is used up and usage stops at zero, as `allowed` answers an
    /// entitlement check. A customer without a wallet does not prepay and is always allowed.
    pub allowed: bool,

    /// When `balance` was computed.
    pub as_of: chrono::DateTime<chrono::Utc>,

    /// Credit on account net of the usage not invoiced yet that it will pay, in minor units of
    /// `currency` or `credit_unit`; with `product` or `subscription`, only the credit that can
    /// pay it.
    pub balance: i64,

    /// The credit unit checked; absent for a currency.
    pub credit_unit: Option<CreditUnitRef>,

    /// Decimal places of `credit_unit`: `balance` is in integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when a credit unit was checked.
    pub currency: Option<String>,

    /// Usage is refused as soon as the credit is used up.
    pub denies_at_zero: bool,

    /// The credit is used up, whether or not usage stops: warn without refusing.
    pub exhausted: bool,

    /// Age of `balance`, in milliseconds.
    pub lag_ms: i64,

    /// With `subscription` only: the part of `balance` that belongs to no subscription, which the
    /// customer's other subscriptions can spend too.
    pub shared_balance: Option<i64>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletCheck {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        allowed: bool,
        as_of: chrono::DateTime<chrono::Utc>,
        balance: i64,
        denies_at_zero: bool,
        exhausted: bool,
        lag_ms: i64,
    ) -> Self {
        Self {
            allowed,
            as_of,
            balance,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            denies_at_zero,
            exhausted,
            lag_ms,
            shared_balance: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletCheck {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("allowed")?;
        let field_1 = fields.required("as_of")?;
        let field_2 = fields.required("balance")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.optional("credit_unit_precision")?;
        let field_5 = fields.optional("currency")?;
        let field_6 = fields.required("denies_at_zero")?;
        let field_7 = fields.required("exhausted")?;
        let field_8 = fields.required("lag_ms")?;
        let field_9 = fields.optional("shared_balance")?;
        let rest = fields.rest()?;
        Ok(Self {
            allowed: field_0,
            as_of: field_1,
            balance: field_2,
            credit_unit: field_3,
            credit_unit_precision: field_4,
            currency: field_5,
            denies_at_zero: field_6,
            exhausted: field_7,
            lag_ms: field_8,
            shared_balance: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletCheck {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("allowed", &self.allowed)?;
        out.put("as_of", &self.as_of)?;
        out.put("balance", &self.balance)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("denies_at_zero", &self.denies_at_zero)?;
        out.put("exhausted", &self.exhausted)?;
        out.put("lag_ms", &self.lag_ms)?;
        crate::models::codec::put_some(out, "shared_balance", &self.shared_balance)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletCheck {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletCheck {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
