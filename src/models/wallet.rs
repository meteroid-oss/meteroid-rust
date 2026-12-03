// this file is @generated
use super::{
    auto_top_up::AutoTopUp, currency::Currency, subscription_credit::SubscriptionCredit,
    usage_at_zero::UsageAtZero,
};

/// A customer's credit in one currency or credit unit. Amounts are minor units of it. Read with
/// `subscription_id`, every amount counts only the credit that subscription can use.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Wallet {
    /// When `balance` and `unbilled_usage` were computed. They follow usage within a few seconds
    /// while the balance is near zero or a threshold, and within a minute otherwise.
    pub as_of: Option<chrono::DateTime<chrono::Utc>>,

    /// Automatic top-up of the credit that applies to ALL charges; absent when never set.
    pub auto_top_up: Option<AutoTopUp>,

    /// What the customer has left: `credit_on_account` minus the part of `unbilled_usage` that
    /// credit will pay. Never negative: usage beyond the credit stays in `unbilled_usage`, to be
    /// invoiced. Low-balance alerts use it; automatic top-ups watch only its part that pays any
    /// charge (credit that belongs to no subscription and is not limited to usage or products).
    /// Absent, with `unbilled_usage` and `as_of`, until the customer's usage has been priced once.
    /// With `subscription_id`: the credit that subscription can spend once every subscription's
    /// unbilled usage is paid, minus its own unbilled usage no credit pays (negative then), as
    /// `GET /wallets/check` reads it. Credit restricted to products it is not charged for is
    /// left out. Credit that belongs to no subscription counts in the balance of every
    /// subscription that can use it (see `shared_balance`): never add subscriptions' balances up.
    pub balance: Option<i64>,

    /// The ledger total: credit granted and effective, not yet applied to an invoice or expired,
    /// whatever it applies to. Usage not invoiced yet is not deducted (see `balance`).
    pub credit_on_account: i64,

    /// The part of `credit_on_account` that pays only usage charges.
    pub credit_on_account_usage_only: i64,

    /// The credit unit (its code) the wallet holds; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent for a credit unit wallet.
    pub currency: Option<Currency>,

    /// Ascending, distinct, at most 5. `wallet.balance_low` fires once when `balance` falls below
    /// one; a drop below several at once fires once, for the lowest. All credit counts, including
    /// credit that belongs to a subscription or is limited to usage or products, which
    /// `wallet.depleted` leaves out: a wallet can be depleted without an alert firing.
    pub low_balance_thresholds: Vec<i64>,

    /// Usage stops as soon as the credit is used up, for at least one active subscription: by
    /// `usage_at_zero`, or by the plan of a subscription charging usage in this wallet.
    pub pauses_at_zero: bool,

    /// With `subscription_id` only: the part of `balance` that belongs to no subscription, which
    /// the customer's other subscriptions can spend too.
    pub shared_balance: Option<i64>,

    /// The part of `credit_on_account` that belongs to a subscription, which only that
    /// subscription's charges can use, per subscription. The rest pays any subscription.
    pub subscription_credit: Vec<SubscriptionCredit>,

    /// Usage recorded and priced but not invoiced yet, tax included, in minor units: what the
    /// next invoices will charge for it, paid from credit as far as the credit goes. With
    /// `subscription_id`, that subscription's usage only; other subscriptions' usage paid from
    /// shared credit still lowers `balance`.
    pub unbilled_usage: Option<i64>,

    /// Credit unit wallets: the price this customer agreed for one credit, in major units of
    /// `unit_price_currency`, as a decimal string (e.g. "0.0008"). Purchases and automatic
    /// top-ups in that currency charge it instead of the list price, unless a purchase sets its
    /// own `unit_price`. Absent: the list price applies.
    pub unit_price: Option<String>,

    /// The currency of `unit_price`: the customer's currency when it was set. Absent with it.
    pub unit_price_currency: Option<Currency>,

    /// Credit granted that takes effect later.
    pub upcoming_credit: i64,

    /// What this customer's usage does once the credit a subscription can use for it is used up
    /// (its own credit, credit that belongs to no subscription, and credit limited to the product:
    /// the `balance` of `GET /wallets/check`). `FOLLOW_PLAN` applies the "when credit runs out"
    /// rule of each subscription's plan.
    pub usage_at_zero: UsageAtZero,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Wallet {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_on_account: i64,
        credit_on_account_usage_only: i64,
        low_balance_thresholds: Vec<i64>,
        pauses_at_zero: bool,
        subscription_credit: Vec<SubscriptionCredit>,
        upcoming_credit: i64,
        usage_at_zero: impl Into<UsageAtZero>,
    ) -> Self {
        Self {
            as_of: None,
            auto_top_up: None,
            balance: None,
            credit_on_account,
            credit_on_account_usage_only,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            low_balance_thresholds,
            pauses_at_zero,
            shared_balance: None,
            subscription_credit,
            unbilled_usage: None,
            unit_price: None,
            unit_price_currency: None,
            upcoming_credit,
            usage_at_zero: usage_at_zero.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Wallet {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("as_of")?;
        let field_1 = fields.optional("auto_top_up")?;
        let field_2 = fields.optional("balance")?;
        let field_3 = fields.required("credit_on_account")?;
        let field_4 = fields.required("credit_on_account_usage_only")?;
        let field_5 = fields.optional("credit_unit")?;
        let field_6 = fields.optional("credit_unit_precision")?;
        let field_7 = fields.optional("currency")?;
        let field_8 = fields.required("low_balance_thresholds")?;
        let field_9 = fields.required("pauses_at_zero")?;
        let field_10 = fields.optional("shared_balance")?;
        let field_11 = fields.required("subscription_credit")?;
        let field_12 = fields.optional("unbilled_usage")?;
        let field_13 = fields.optional("unit_price")?;
        let field_14 = fields.optional("unit_price_currency")?;
        let field_15 = fields.required("upcoming_credit")?;
        let field_16 = fields.required("usage_at_zero")?;
        let rest = fields.rest()?;
        Ok(Self {
            as_of: field_0,
            auto_top_up: field_1,
            balance: field_2,
            credit_on_account: field_3,
            credit_on_account_usage_only: field_4,
            credit_unit: field_5,
            credit_unit_precision: field_6,
            currency: field_7,
            low_balance_thresholds: field_8,
            pauses_at_zero: field_9,
            shared_balance: field_10,
            subscription_credit: field_11,
            unbilled_usage: field_12,
            unit_price: field_13,
            unit_price_currency: field_14,
            upcoming_credit: field_15,
            usage_at_zero: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Wallet {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "as_of", &self.as_of)?;
        crate::models::codec::put_some(out, "auto_top_up", &self.auto_top_up)?;
        crate::models::codec::put_some(out, "balance", &self.balance)?;
        out.put("credit_on_account", &self.credit_on_account)?;
        out.put(
            "credit_on_account_usage_only",
            &self.credit_on_account_usage_only,
        )?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("low_balance_thresholds", &self.low_balance_thresholds)?;
        out.put("pauses_at_zero", &self.pauses_at_zero)?;
        crate::models::codec::put_some(out, "shared_balance", &self.shared_balance)?;
        out.put("subscription_credit", &self.subscription_credit)?;
        crate::models::codec::put_some(out, "unbilled_usage", &self.unbilled_usage)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::put_some(out, "unit_price_currency", &self.unit_price_currency)?;
        out.put("upcoming_credit", &self.upcoming_credit)?;
        out.put("usage_at_zero", &self.usage_at_zero)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Wallet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Wallet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
