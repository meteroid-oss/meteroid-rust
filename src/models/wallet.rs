// this file is @generated
use super::{
    auto_top_up::AutoTopUp, credit_unit_ref::CreditUnitRef,
    subscription_credit::SubscriptionCredit, unit_price::UnitPrice, usage_at_zero::UsageAtZero,
};

/// A customer's credit in one currency or credit unit. The customer's own currency is always
/// listed, even empty.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Wallet {
    /// When `balance` and `unbilled_usage` were computed.
    pub as_of: Option<chrono::DateTime<chrono::Utc>>,

    /// Its automatic top-up; absent when none is set.
    pub auto_top_up: Option<AutoTopUp>,

    /// `credit_on_account` less the part of `unbilled_usage` credit will pay; never negative.
    /// Absent until the customer's usage was priced once.
    pub balance: Option<i64>,

    /// Credit granted, in effect, not applied to an invoice nor expired; usage not invoiced yet is
    /// not deducted (see `balance`).
    pub credit_on_account: i64,

    /// The credit unit; absent for a currency.
    pub credit_unit: Option<CreditUnitRef>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent for a credit unit wallet.
    pub currency: Option<String>,

    /// Usage is refused once the credit is used up, for one active subscription at least.
    pub denies_at_zero: bool,

    /// Balances sending `wallet.balance_low` once crossed downward; ascending, at most 5.
    pub low_balance_thresholds: Vec<i64>,

    /// The part of `credit_on_account` only one subscription can use, per subscription.
    pub subscription_credit: Vec<SubscriptionCredit>,

    /// Usage priced but not invoiced yet, tax included.
    pub unbilled_usage: Option<i64>,

    /// A credit unit wallet: the customer's agreed price per credit; the list price when absent.
    pub unit_price: Option<UnitPrice>,

    /// Credit granted that takes effect later.
    pub upcoming_credit: i64,

    /// What the customer's usage does once the credit runs out, as set for this customer.
    pub usage_at_zero: UsageAtZero,

    /// The part of `credit_on_account` that pays only usage charges.
    pub usage_only_credit: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Wallet {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_on_account: i64,
        denies_at_zero: bool,
        low_balance_thresholds: Vec<i64>,
        subscription_credit: Vec<SubscriptionCredit>,
        upcoming_credit: i64,
        usage_at_zero: impl Into<UsageAtZero>,
        usage_only_credit: i64,
    ) -> Self {
        Self {
            as_of: None,
            auto_top_up: None,
            balance: None,
            credit_on_account,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            denies_at_zero,
            low_balance_thresholds,
            subscription_credit,
            unbilled_usage: None,
            unit_price: None,
            upcoming_credit,
            usage_at_zero: usage_at_zero.into(),
            usage_only_credit,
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
        let field_4 = fields.optional("credit_unit")?;
        let field_5 = fields.optional("credit_unit_precision")?;
        let field_6 = fields.optional("currency")?;
        let field_7 = fields.required("denies_at_zero")?;
        let field_8 = fields.required("low_balance_thresholds")?;
        let field_9 = fields.required("subscription_credit")?;
        let field_10 = fields.optional("unbilled_usage")?;
        let field_11 = fields.optional("unit_price")?;
        let field_12 = fields.required("upcoming_credit")?;
        let field_13 = fields.required("usage_at_zero")?;
        let field_14 = fields.required("usage_only_credit")?;
        let rest = fields.rest()?;
        Ok(Self {
            as_of: field_0,
            auto_top_up: field_1,
            balance: field_2,
            credit_on_account: field_3,
            credit_unit: field_4,
            credit_unit_precision: field_5,
            currency: field_6,
            denies_at_zero: field_7,
            low_balance_thresholds: field_8,
            subscription_credit: field_9,
            unbilled_usage: field_10,
            unit_price: field_11,
            upcoming_credit: field_12,
            usage_at_zero: field_13,
            usage_only_credit: field_14,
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
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("denies_at_zero", &self.denies_at_zero)?;
        out.put("low_balance_thresholds", &self.low_balance_thresholds)?;
        out.put("subscription_credit", &self.subscription_credit)?;
        crate::models::codec::put_some(out, "unbilled_usage", &self.unbilled_usage)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        out.put("upcoming_credit", &self.upcoming_credit)?;
        out.put("usage_at_zero", &self.usage_at_zero)?;
        out.put("usage_only_credit", &self.usage_only_credit)?;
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
