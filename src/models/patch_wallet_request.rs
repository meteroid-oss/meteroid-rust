// this file is @generated
use super::{auto_top_up_write_request::AutoTopUpWriteRequest, usage_at_zero::UsageAtZero};

/// Partial update of a wallet's configuration: omit a field to leave it unchanged.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatchWalletRequest {
    /// Omit to leave the automatic top-up unchanged; `null` turns it off and removes its terms and
    /// the customer's confirmation; an object replaces the terms. Sending the stored terms
    /// unchanged changes nothing: a stopped rule stays stopped. Terms the customer confirmed in
    /// their portal and that this request changes stop until the customer confirms them again.
    /// Terms you created run as sent, and changing them lifts a stop caused by failed or reversed
    /// payments; otherwise such a stop lifts when the customer confirms the terms in their portal.
    /// Terms sent after a `null` are yours: an earlier confirmation does not carry over. Terms
    /// that turn automatic top-up on, or change what it charges, without the customer's
    /// confirmation need `customer_consent_attested`.
    pub auto_top_up: Option<Option<AutoTopUpWriteRequest>>,

    /// Ascending, distinct, at most 5, non-negative. Omit to leave unchanged; an empty list
    /// clears every threshold.
    pub low_balance_thresholds: Option<Option<Vec<i64>>>,

    /// Credit unit wallets: the price this customer agreed for one credit, in major units of the
    /// customer's currency, as a decimal string (positive, at most 12 decimal places). Purchases
    /// and automatic top-ups default to it instead of the list price. Omit to leave it unchanged;
    /// `null` returns the customer to the list price. A change applies to purchases quoted after
    /// it. An automatic top-up keeps running at the new price when it is at or below the price
    /// its terms were authorized at, and stops until they are confirmed again when it is above.
    pub unit_price: Option<Option<String>>,

    /// See `Wallet.usage_at_zero`. Omit to leave unchanged.
    pub usage_at_zero: Option<Option<UsageAtZero>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PatchWalletRequest {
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
    pub fn auto_top_up(mut self, auto_top_up: impl Into<AutoTopUpWriteRequest>) -> Self {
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
    pub fn unit_price(mut self, unit_price: impl Into<String>) -> Self {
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

impl crate::models::codec::Decode for PatchWalletRequest {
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

impl crate::models::codec::Encode for PatchWalletRequest {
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

impl serde::Serialize for PatchWalletRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PatchWalletRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
