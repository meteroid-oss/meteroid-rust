// this file is @generated
use super::spend_limit_action::SpendLimitAction;

/// A merge patch of the amount, the thresholds, the action or `notify_customer`; the currency
/// and `set_by` are fixed at creation. No field can be removed (`null`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSpendLimit {
    pub action: Option<Option<SpendLimitAction>>,

    /// In minor units of the limit's currency.
    pub amount: Option<Option<i64>>,

    /// Required: the `version` you read. A limit changed since (by the customer, from the
    /// portal) is refused with 409.
    pub expected_version: Option<Option<i32>>,

    pub notify_customer: Option<Option<bool>>,

    /// Whole percents of the amount (1 to 1000, at most 10), replacing the list.
    pub threshold_percents: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateSpendLimit {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            action: None,
            amount: None,
            expected_version: None,
            notify_customer: None,
            threshold_percents: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `action`.
    #[must_use]
    pub fn action(mut self, action: impl Into<SpendLimitAction>) -> Self {
        self.action = Some(Some(action.into()));
        self
    }

    /// Sends `action` as `null`, clearing it.
    #[must_use]
    pub fn clear_action(mut self) -> Self {
        self.action = Some(None);
        self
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

    /// Sets `expected_version`.
    #[must_use]
    pub fn expected_version(mut self, expected_version: impl Into<i32>) -> Self {
        self.expected_version = Some(Some(expected_version.into()));
        self
    }

    /// Sends `expected_version` as `null`, clearing it.
    #[must_use]
    pub fn clear_expected_version(mut self) -> Self {
        self.expected_version = Some(None);
        self
    }

    /// Sets `notify_customer`.
    #[must_use]
    pub fn notify_customer(mut self, notify_customer: impl Into<bool>) -> Self {
        self.notify_customer = Some(Some(notify_customer.into()));
        self
    }

    /// Sends `notify_customer` as `null`, clearing it.
    #[must_use]
    pub fn clear_notify_customer(mut self) -> Self {
        self.notify_customer = Some(None);
        self
    }

    /// Sets `threshold_percents`.
    #[must_use]
    pub fn threshold_percents(mut self, threshold_percents: impl Into<Vec<String>>) -> Self {
        self.threshold_percents = Some(Some(threshold_percents.into()));
        self
    }

    /// Sends `threshold_percents` as `null`, clearing it.
    #[must_use]
    pub fn clear_threshold_percents(mut self) -> Self {
        self.threshold_percents = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateSpendLimit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("action")?;
        let field_1 = fields.nullable("amount")?;
        let field_2 = fields.nullable("expected_version")?;
        let field_3 = fields.nullable("notify_customer")?;
        let field_4 = fields.nullable("threshold_percents")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            expected_version: field_2,
            notify_customer: field_3,
            threshold_percents: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateSpendLimit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "action", &self.action)?;
        crate::models::codec::put_some(out, "amount", &self.amount)?;
        crate::models::codec::put_some(out, "expected_version", &self.expected_version)?;
        crate::models::codec::put_some(out, "notify_customer", &self.notify_customer)?;
        crate::models::codec::put_some(out, "threshold_percents", &self.threshold_percents)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateSpendLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateSpendLimit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
