// this file is @generated
use super::{auto_top_up_input::AutoTopUpInput, usage_at_zero::UsageAtZero};

/// A merge patch of a wallet's settings: a field left out is unchanged. `null` clears the
/// thresholds, turns automatic top-up off (removing its terms) and returns the customer to the
/// unit's list price; an `auto_top_up` object replaces the terms whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateWallet {
    /// The terms of its automatic top-up, replaced whole; `null` turns it off and removes them.
    pub auto_top_up: Option<Option<AutoTopUpInput>>,

    /// Ascending, distinct, non-negative, at most 5.
    pub low_balance_thresholds: Option<Option<Vec<i64>>>,

    /// Credit unit wallets: a decimal string, in major units of the customer's currency.
    pub unit_price: Option<Option<rust_decimal::Decimal>>,

    /// What the customer's usage does once the credit runs out.
    pub usage_at_zero: Option<Option<UsageAtZero>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateWallet {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            auto_top_up: None,
            low_balance_thresholds: None,
            unit_price: None,
            usage_at_zero: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `auto_top_up`.
    #[must_use]
    pub fn auto_top_up(mut self, auto_top_up: impl Into<AutoTopUpInput>) -> Self {
        self.auto_top_up = Some(Some(auto_top_up.into()));
        self
    }

    /// Sends `auto_top_up` as `null`, clearing it.
    #[must_use]
    pub fn clear_auto_top_up(mut self) -> Self {
        self.auto_top_up = Some(None);
        self
    }

    /// Sets `low_balance_thresholds`.
    #[must_use]
    pub fn low_balance_thresholds(mut self, low_balance_thresholds: impl Into<Vec<i64>>) -> Self {
        self.low_balance_thresholds = Some(Some(low_balance_thresholds.into()));
        self
    }

    /// Sends `low_balance_thresholds` as `null`, clearing it.
    #[must_use]
    pub fn clear_low_balance_thresholds(mut self) -> Self {
        self.low_balance_thresholds = Some(None);
        self
    }

    /// Sets `unit_price`.
    #[must_use]
    pub fn unit_price(mut self, unit_price: impl Into<rust_decimal::Decimal>) -> Self {
        self.unit_price = Some(Some(unit_price.into()));
        self
    }

    /// Sends `unit_price` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_price(mut self) -> Self {
        self.unit_price = Some(None);
        self
    }

    /// Sets `usage_at_zero`.
    #[must_use]
    pub fn usage_at_zero(mut self, usage_at_zero: impl Into<UsageAtZero>) -> Self {
        self.usage_at_zero = Some(Some(usage_at_zero.into()));
        self
    }

    /// Sends `usage_at_zero` as `null`, clearing it.
    #[must_use]
    pub fn clear_usage_at_zero(mut self) -> Self {
        self.usage_at_zero = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateWallet {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("auto_top_up")?;
        let field_1 = fields.nullable("low_balance_thresholds")?;
        let field_2 = fields.nullable("unit_price")?;
        let field_3 = fields.nullable("usage_at_zero")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_top_up: field_0,
            low_balance_thresholds: field_1,
            unit_price: field_2,
            usage_at_zero: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateWallet {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_top_up", &self.auto_top_up)?;
        crate::models::codec::put_some(
            out,
            "low_balance_thresholds",
            &self.low_balance_thresholds,
        )?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::put_some(out, "usage_at_zero", &self.usage_at_zero)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateWallet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateWallet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
