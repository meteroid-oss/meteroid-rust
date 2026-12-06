// this file is @generated
use super::{end_term_early::EndTermEarly, when::When};

/// A cancellation of the subscription.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CancelSubscription {
    /// Ends the contract term early: a cancellation dated before the first day its term lets
    /// the subscription end, which a lock-in (`at_term_end`) refuses without it (`409`).
    /// Recorded with its reason on the subscription's activity. Refused when the term lets the
    /// subscription end then (`422`).
    pub end_term_early: Option<Option<EndTermEarly>>,

    /// Why it is cancelled, kept with the cancellation; blank reads as none (`end_term_early`'s
    /// reason then).
    pub reason: Option<Option<String>>,

    /// Required: `immediate`, `period_end` or `date` (today or later, not after the
    /// subscription's own end).
    pub when: Option<Option<When>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancelSubscription {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            end_term_early: None,
            reason: None,
            when: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `end_term_early`.
    #[must_use]
    pub fn end_term_early(mut self, end_term_early: impl Into<EndTermEarly>) -> Self {
        self.end_term_early = Some(Some(end_term_early.into()));
        self
    }

    /// Sends `end_term_early` as `null`, clearing it.
    #[must_use]
    pub fn clear_end_term_early(mut self) -> Self {
        self.end_term_early = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }

    /// Sets `when`.
    #[must_use]
    pub fn when(mut self, when: impl Into<When>) -> Self {
        self.when = Some(Some(when.into()));
        self
    }

    /// Sends `when` as `null`, clearing it.
    #[must_use]
    pub fn clear_when(mut self) -> Self {
        self.when = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CancelSubscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("end_term_early")?;
        let field_1 = fields.nullable("reason")?;
        let field_2 = fields.nullable("when")?;
        let rest = fields.rest()?;
        Ok(Self {
            end_term_early: field_0,
            reason: field_1,
            when: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancelSubscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "end_term_early", &self.end_term_early)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "when", &self.when)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancelSubscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancelSubscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
