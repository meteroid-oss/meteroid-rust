// this file is @generated
use super::{spend_limit_action::SpendLimitAction, spend_limit_set_by::SpendLimitSetBy};

/// A spend limit to set on the customer.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateSpendLimit {
    /// `notify` when left out.
    pub action: Option<Option<SpendLimitAction>>,

    /// In minor units of the currency.
    pub amount: i64,

    /// An ISO 4217 currency the customer is billed in. A customer has one live limit per
    /// currency set by you, and one set by the customer.
    pub currency: String,

    /// Whether the customer receives its alerts by email; by default, only for a limit
    /// `set_by` the customer.
    pub notify_customer: Option<Option<bool>>,

    /// `tenant` when left out; `customer` sets it on the customer's behalf, as if from the
    /// portal, so they can change it there.
    pub set_by: Option<Option<SpendLimitSetBy>>,

    /// Whole percents of the amount (1 to 1000, at most 10); 50, 80 and 100 when left out.
    /// Reaching the amount always sends an alert.
    pub threshold_percents: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateSpendLimit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, currency: impl Into<String>) -> Self {
        Self {
            action: None,
            amount,
            currency: currency.into(),
            notify_customer: None,
            set_by: None,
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

    /// Sets `set_by`.
    #[must_use]
    pub fn set_by(mut self, set_by: impl Into<SpendLimitSetBy>) -> Self {
        self.set_by = Some(Some(set_by.into()));
        self
    }

    /// Sends `set_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_set_by(mut self) -> Self {
        self.set_by = Some(None);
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

impl crate::models::codec::Decode for CreateSpendLimit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("action")?;
        let field_1 = fields.required("amount")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.nullable("notify_customer")?;
        let field_4 = fields.nullable("set_by")?;
        let field_5 = fields.nullable("threshold_percents")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            currency: field_2,
            notify_customer: field_3,
            set_by: field_4,
            threshold_percents: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateSpendLimit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "action", &self.action)?;
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "notify_customer", &self.notify_customer)?;
        crate::models::codec::put_some(out, "set_by", &self.set_by)?;
        crate::models::codec::put_some(out, "threshold_percents", &self.threshold_percents)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateSpendLimit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateSpendLimit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
