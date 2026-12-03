// this file is @generated
use super::currency::Currency;

/// Whether a customer may keep consuming what their prepaid credit pays for.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletCheck {
    /// When `balance` was computed.
    pub as_of: chrono::DateTime<chrono::Utc>,

    /// The balance: credit on account net of the usage not invoiced yet that it will pay, in
    /// minor units of `currency` or `credit_unit`; never negative for the customer as a whole,
    /// as `balance` of `GET /wallets`. With `product_id`, only the credit that can pay for that
    /// product, net of its usage no credit covers. With `subscription_id`, only the credit that
    /// subscription can spend (credit restricted to products it is not charged for left out),
    /// net of its usage no credit covers; credit that belongs to no subscription counts in every
    /// subscription's balance (see `shared_balance`).
    pub balance: i64,

    /// The credit unit (its code) checked; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: `balance` is in integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when a credit unit was checked.
    pub currency: Option<Currency>,

    /// Always false: `balance` may lag usage by a few seconds (see `as_of`), and the answer is
    /// cached for one second.
    pub exact: bool,

    /// True once `balance` is at or below zero, or, with `subscription_id`, once no credit is
    /// left for some of its usage. Independent of `has_access`: a wallet that allows overage
    /// still reports this, so the caller can warn without refusing.
    pub exhausted: bool,

    /// False only once `balance` is at or below zero and `blocks_when_exhausted` is true.
    /// Customers without a wallet in `currency` do not prepay, and always have access. With
    /// `subscription_id`: false when `blocks_when_exhausted` is true and no credit that
    /// subscription can spend is left for some of its usage (of `product_id` when given), as the
    /// access gate refuses it; a subscription charged no usage in the wallet keeps access.
    pub has_access: bool,

    /// Age of `balance`, in milliseconds.
    pub lag_ms: i64,

    /// Whether usage is refused as soon as the credit is used up: the wallet's `usage_at_zero`,
    /// else the plan of the subscription checked (of any active subscription without one). A plan
    /// that invoices usage up to a cap refuses it past the cap only, as `has_access` reports.
    pub pauses_at_zero: bool,

    /// With `subscription_id` only: the part of `balance` that belongs to no subscription, which
    /// the customer's other subscriptions can spend too.
    pub shared_balance: Option<i64>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletCheck {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        as_of: chrono::DateTime<chrono::Utc>,
        balance: i64,
        exact: bool,
        exhausted: bool,
        has_access: bool,
        lag_ms: i64,
        pauses_at_zero: bool,
    ) -> Self {
        Self {
            as_of,
            balance,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            exact,
            exhausted,
            has_access,
            lag_ms,
            pauses_at_zero,
            shared_balance: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletCheck {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("as_of")?;
        let field_1 = fields.required("balance")?;
        let field_2 = fields.optional("credit_unit")?;
        let field_3 = fields.optional("credit_unit_precision")?;
        let field_4 = fields.optional("currency")?;
        let field_5 = fields.required("exact")?;
        let field_6 = fields.required("exhausted")?;
        let field_7 = fields.required("has_access")?;
        let field_8 = fields.required("lag_ms")?;
        let field_9 = fields.required("pauses_at_zero")?;
        let field_10 = fields.optional("shared_balance")?;
        let rest = fields.rest()?;
        Ok(Self {
            as_of: field_0,
            balance: field_1,
            credit_unit: field_2,
            credit_unit_precision: field_3,
            currency: field_4,
            exact: field_5,
            exhausted: field_6,
            has_access: field_7,
            lag_ms: field_8,
            pauses_at_zero: field_9,
            shared_balance: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletCheck {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("as_of", &self.as_of)?;
        out.put("balance", &self.balance)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("exact", &self.exact)?;
        out.put("exhausted", &self.exhausted)?;
        out.put("has_access", &self.has_access)?;
        out.put("lag_ms", &self.lag_ms)?;
        out.put("pauses_at_zero", &self.pauses_at_zero)?;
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
