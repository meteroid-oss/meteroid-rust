// this file is @generated
use super::auto_top_up_method::AutoTopUpMethod;

/// The terms of an automatic top-up, replaced whole. `fixed` takes `amount`, `to_target` a
/// `target` above `threshold`.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoTopUpInput {
    /// With `fixed`: the credit each top-up buys, in minor units of the wallet.
    pub amount: Option<Option<i64>>,

    /// Credit unit wallets: authorize today's price per credit, lifting a stop a price increase
    /// caused.
    pub at_current_price: Option<bool>,

    /// Attests the customer agreed to automatic charges on these terms. Required to turn
    /// automatic top-up on, or to change what it charges, without the customer confirming in the
    /// portal.
    pub customer_consent_attested: Option<bool>,

    /// Most charged in a rolling day, tax included.
    pub daily_cap: Option<Option<i64>>,

    /// Largest single charge.
    pub maximum: Option<Option<i64>>,

    /// How much each top-up buys.
    pub method: AutoTopUpMethod,

    /// Smallest single charge.
    pub minimum: Option<Option<i64>>,

    /// Most charged in a calendar month (UTC), tax included.
    pub monthly_cap: Option<Option<i64>>,

    /// A payment method id; the customer's default at each top-up when left out.
    pub payment_method: Option<Option<String>>,

    /// With `to_target`: the balance each top-up buys back up to, above `threshold`.
    pub target: Option<Option<i64>>,

    /// The balance a top-up is bought at, in minor units of the wallet.
    pub threshold: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(method: impl Into<AutoTopUpMethod>, threshold: i64) -> Self {
        Self {
            amount: None,
            at_current_price: None,
            customer_consent_attested: None,
            daily_cap: None,
            maximum: None,
            method: method.into(),
            minimum: None,
            monthly_cap: None,
            payment_method: None,
            target: None,
            threshold,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `amount`.
    #[must_use]
    pub fn amount(mut self, amount: impl Into<i64>) -> Self {
        self.amount = Some(Some(amount.into()));
        self
    }

    /// Sends `amount` as `null`, clearing it.
    #[must_use]
    pub fn clear_amount(mut self) -> Self {
        self.amount = Some(None);
        self
    }

    /// Sets `at_current_price`.
    #[must_use]
    pub fn at_current_price(mut self, at_current_price: impl Into<bool>) -> Self {
        self.at_current_price = Some(at_current_price.into());
        self
    }

    /// Sets `customer_consent_attested`.
    #[must_use]
    pub fn customer_consent_attested(mut self, customer_consent_attested: impl Into<bool>) -> Self {
        self.customer_consent_attested = Some(customer_consent_attested.into());
        self
    }

    /// Sets `daily_cap`.
    #[must_use]
    pub fn daily_cap(mut self, daily_cap: impl Into<i64>) -> Self {
        self.daily_cap = Some(Some(daily_cap.into()));
        self
    }

    /// Sends `daily_cap` as `null`, clearing it.
    #[must_use]
    pub fn clear_daily_cap(mut self) -> Self {
        self.daily_cap = Some(None);
        self
    }

    /// Sets `maximum`.
    #[must_use]
    pub fn maximum(mut self, maximum: impl Into<i64>) -> Self {
        self.maximum = Some(Some(maximum.into()));
        self
    }

    /// Sends `maximum` as `null`, clearing it.
    #[must_use]
    pub fn clear_maximum(mut self) -> Self {
        self.maximum = Some(None);
        self
    }

    /// Sets `minimum`.
    #[must_use]
    pub fn minimum(mut self, minimum: impl Into<i64>) -> Self {
        self.minimum = Some(Some(minimum.into()));
        self
    }

    /// Sends `minimum` as `null`, clearing it.
    #[must_use]
    pub fn clear_minimum(mut self) -> Self {
        self.minimum = Some(None);
        self
    }

    /// Sets `monthly_cap`.
    #[must_use]
    pub fn monthly_cap(mut self, monthly_cap: impl Into<i64>) -> Self {
        self.monthly_cap = Some(Some(monthly_cap.into()));
        self
    }

    /// Sends `monthly_cap` as `null`, clearing it.
    #[must_use]
    pub fn clear_monthly_cap(mut self) -> Self {
        self.monthly_cap = Some(None);
        self
    }

    /// Sets `payment_method`.
    #[must_use]
    pub fn payment_method(mut self, payment_method: impl Into<String>) -> Self {
        self.payment_method = Some(Some(payment_method.into()));
        self
    }

    /// Sends `payment_method` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_method(mut self) -> Self {
        self.payment_method = Some(None);
        self
    }

    /// Sets `target`.
    #[must_use]
    pub fn target(mut self, target: impl Into<i64>) -> Self {
        self.target = Some(Some(target.into()));
        self
    }

    /// Sends `target` as `null`, clearing it.
    #[must_use]
    pub fn clear_target(mut self) -> Self {
        self.target = Some(None);
        self
    }
}

impl crate::models::codec::Decode for AutoTopUpInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("amount")?;
        let field_1 = fields.optional("at_current_price")?;
        let field_2 = fields.optional("customer_consent_attested")?;
        let field_3 = fields.nullable("daily_cap")?;
        let field_4 = fields.nullable("maximum")?;
        let field_5 = fields.required("method")?;
        let field_6 = fields.nullable("minimum")?;
        let field_7 = fields.nullable("monthly_cap")?;
        let field_8 = fields.nullable("payment_method")?;
        let field_9 = fields.nullable("target")?;
        let field_10 = fields.required("threshold")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            at_current_price: field_1,
            customer_consent_attested: field_2,
            daily_cap: field_3,
            maximum: field_4,
            method: field_5,
            minimum: field_6,
            monthly_cap: field_7,
            payment_method: field_8,
            target: field_9,
            threshold: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amount", &self.amount)?;
        crate::models::codec::put_some(out, "at_current_price", &self.at_current_price)?;
        crate::models::codec::put_some(
            out,
            "customer_consent_attested",
            &self.customer_consent_attested,
        )?;
        crate::models::codec::put_some(out, "daily_cap", &self.daily_cap)?;
        crate::models::codec::put_some(out, "maximum", &self.maximum)?;
        out.put("method", &self.method)?;
        crate::models::codec::put_some(out, "minimum", &self.minimum)?;
        crate::models::codec::put_some(out, "monthly_cap", &self.monthly_cap)?;
        crate::models::codec::put_some(out, "payment_method", &self.payment_method)?;
        crate::models::codec::put_some(out, "target", &self.target)?;
        out.put("threshold", &self.threshold)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
