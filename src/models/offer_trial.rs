// this file is @generated
use super::{
    plan_ref::PlanRef, trial_at_end::TrialAtEnd,
    trial_missing_payment_method::TrialMissingPaymentMethod,
    trial_payment_method::TrialPaymentMethod,
};

/// An offer's trial: a free period before billing, and what its end does.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferTrial {
    pub at_end: TrialAtEnd,

    /// Its length in days.
    pub days: i32,

    /// The plan whose entitlements it gives over the subscription's own (a reverse trial); null:
    /// the subscription's plan's.
    pub entitlements_from: Option<PlanRef>,

    pub missing_payment_method: TrialMissingPaymentMethod,

    pub payment_method: TrialPaymentMethod,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferTrial {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        at_end: impl Into<TrialAtEnd>,
        days: i32,
        missing_payment_method: impl Into<TrialMissingPaymentMethod>,
        payment_method: impl Into<TrialPaymentMethod>,
    ) -> Self {
        Self {
            at_end: at_end.into(),
            days,
            entitlements_from: None,
            missing_payment_method: missing_payment_method.into(),
            payment_method: payment_method.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("at_end")?;
        let field_1 = fields.required("days")?;
        let field_2 = fields.optional("entitlements_from")?;
        let field_3 = fields.required("missing_payment_method")?;
        let field_4 = fields.required("payment_method")?;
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

impl crate::models::codec::Encode for OfferTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("at_end", &self.at_end)?;
        out.put("days", &self.days)?;
        out.put("entitlements_from", &self.entitlements_from)?;
        out.put("missing_payment_method", &self.missing_payment_method)?;
        out.put("payment_method", &self.payment_method)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
