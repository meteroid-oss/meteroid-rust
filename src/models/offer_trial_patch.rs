// this file is @generated
use super::{
    trial_at_end_input::TrialAtEndInput,
    trial_missing_payment_method_input::TrialMissingPaymentMethodInput,
    trial_payment_method::TrialPaymentMethod,
};

/// A merge patch of an offer's trial: a field left out is unchanged, `null` clears
/// `entitlements_from`. `days` is required to give a trial to an offer without one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OfferTrialPatch {
    pub at_end: Option<Option<TrialAtEndInput>>,

    pub days: Option<Option<i32>>,

    pub entitlements_from: Option<Option<String>>,

    pub missing_payment_method: Option<Option<TrialMissingPaymentMethodInput>>,

    pub payment_method: Option<Option<TrialPaymentMethod>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferTrialPatch {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            at_end: None,
            days: None,
            entitlements_from: None,
            missing_payment_method: None,
            payment_method: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `at_end`.
    #[must_use]
    pub fn at_end(mut self, at_end: impl Into<TrialAtEndInput>) -> Self {
        self.at_end = Some(Some(at_end.into()));
        self
    }

    /// Sends `at_end` as `null`, clearing it.
    #[must_use]
    pub fn clear_at_end(mut self) -> Self {
        self.at_end = Some(None);
        self
    }

    /// Sets `days`.
    #[must_use]
    pub fn days(mut self, days: impl Into<i32>) -> Self {
        self.days = Some(Some(days.into()));
        self
    }

    /// Sends `days` as `null`, clearing it.
    #[must_use]
    pub fn clear_days(mut self) -> Self {
        self.days = Some(None);
        self
    }

    /// Sets `entitlements_from`.
    #[must_use]
    pub fn entitlements_from(mut self, entitlements_from: impl Into<String>) -> Self {
        self.entitlements_from = Some(Some(entitlements_from.into()));
        self
    }

    /// Sends `entitlements_from` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlements_from(mut self) -> Self {
        self.entitlements_from = Some(None);
        self
    }

    /// Sets `missing_payment_method`.
    #[must_use]
    pub fn missing_payment_method(
        mut self,
        missing_payment_method: impl Into<TrialMissingPaymentMethodInput>,
    ) -> Self {
        self.missing_payment_method = Some(Some(missing_payment_method.into()));
        self
    }

    /// Sends `missing_payment_method` as `null`, clearing it.
    #[must_use]
    pub fn clear_missing_payment_method(mut self) -> Self {
        self.missing_payment_method = Some(None);
        self
    }

    /// Sets `payment_method`.
    #[must_use]
    pub fn payment_method(mut self, payment_method: impl Into<TrialPaymentMethod>) -> Self {
        self.payment_method = Some(Some(payment_method.into()));
        self
    }

    /// Sends `payment_method` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_method(mut self) -> Self {
        self.payment_method = Some(None);
        self
    }
}

impl crate::models::codec::Decode for OfferTrialPatch {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("at_end")?;
        let field_1 = fields.nullable("days")?;
        let field_2 = fields.nullable("entitlements_from")?;
        let field_3 = fields.nullable("missing_payment_method")?;
        let field_4 = fields.nullable("payment_method")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_end: field_0,
            days: field_1,
            entitlements_from: field_2,
            missing_payment_method: field_3,
            payment_method: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferTrialPatch {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        crate::models::codec::put_some(out, "days", &self.days)?;
        crate::models::codec::put_some(out, "entitlements_from", &self.entitlements_from)?;
        crate::models::codec::put_some(
            out,
            "missing_payment_method",
            &self.missing_payment_method,
        )?;
        crate::models::codec::put_some(out, "payment_method", &self.payment_method)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferTrialPatch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferTrialPatch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
