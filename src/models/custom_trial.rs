// this file is @generated
use super::{
    trial_at_end_input::TrialAtEndInput,
    trial_missing_payment_method_input::TrialMissingPaymentMethodInput,
};

/// A trial of its own terms: `days` or an `end_date` (exclusive), one of them. It bills nothing;
/// what it does at its end and without a payment method is the chosen offer's unless given.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomTrial {
    /// What its end does; the chosen offer's trial's when left out, else `convert`.
    pub at_end: Option<TrialAtEndInput>,

    /// 1 to 3,650.
    pub days: Option<i32>,

    /// After the billing start, 3,650 days at most.
    pub end_date: Option<chrono::NaiveDate>,

    /// The plan whose entitlements it gives, by code or id; the chosen offer's trial's when left
    /// out.
    pub entitlements_from: Option<String>,

    /// What a converting end does without a payment method; the chosen offer's trial's when left
    /// out, else `await_payment`.
    pub missing_payment_method: Option<TrialMissingPaymentMethodInput>,

    /// `custom`: names this variant of `SubscriptionTrialInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomTrial {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            at_end: None,
            days: None,
            end_date: None,
            entitlements_from: None,
            missing_payment_method: None,
            r#type: "custom".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `at_end`.
    #[must_use]
    pub fn at_end(mut self, at_end: impl Into<TrialAtEndInput>) -> Self {
        self.at_end = Some(at_end.into());
        self
    }

    /// Sets `days`.
    #[must_use]
    pub fn days(mut self, days: impl Into<i32>) -> Self {
        self.days = Some(days.into());
        self
    }

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(end_date.into());
        self
    }

    /// Sets `entitlements_from`.
    #[must_use]
    pub fn entitlements_from(mut self, entitlements_from: impl Into<String>) -> Self {
        self.entitlements_from = Some(entitlements_from.into());
        self
    }

    /// Sets `missing_payment_method`.
    #[must_use]
    pub fn missing_payment_method(
        mut self,
        missing_payment_method: impl Into<TrialMissingPaymentMethodInput>,
    ) -> Self {
        self.missing_payment_method = Some(missing_payment_method.into());
        self
    }
}

impl crate::models::codec::Decode for CustomTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("at_end")?;
        let field_1 = fields.optional("days")?;
        let field_2 = fields.optional("end_date")?;
        let field_3 = fields.optional("entitlements_from")?;
        let field_4 = fields.optional("missing_payment_method")?;
        let field_5 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_end: field_0,
            days: field_1,
            end_date: field_2,
            entitlements_from: field_3,
            missing_payment_method: field_4,
            r#type: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        crate::models::codec::put_some(out, "days", &self.days)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "entitlements_from", &self.entitlements_from)?;
        crate::models::codec::put_some(
            out,
            "missing_payment_method",
            &self.missing_payment_method,
        )?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `custom`.
impl Default for CustomTrial {
    fn default() -> Self {
        Self {
            at_end: Default::default(),
            days: Default::default(),
            end_date: Default::default(),
            entitlements_from: Default::default(),
            missing_payment_method: Default::default(),
            r#type: "custom".into(),
            extra: serde_json::Map::new(),
        }
    }
}
