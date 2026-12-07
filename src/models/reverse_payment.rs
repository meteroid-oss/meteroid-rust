// this file is @generated
use super::reversal_kind::ReversalKind;

/// A payment recorded by hand, clawed back.
#[derive(Clone, Debug, PartialEq)]
pub struct ReversePayment {
    /// Why it was clawed back.
    pub kind: ReversalKind,

    /// A free-text reason, kept as the payment's `reversal_reason`.
    pub reason: Option<Option<String>>,

    /// When it was clawed back, at most a day ahead; now when left out.
    pub reversed_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReversePayment {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(kind: impl Into<ReversalKind>) -> Self {
        Self {
            kind: kind.into(),
            reason: None,
            reversed_at: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `reversed_at`.
    #[must_use]
    pub fn reversed_at(mut self, reversed_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.reversed_at = Some(Some(reversed_at.into()));
        self
    }

    /// Sends `reversed_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_reversed_at(mut self) -> Self {
        self.reversed_at = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ReversePayment {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("kind")?;
        let field_1 = fields.nullable("reason")?;
        let field_2 = fields.nullable("reversed_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            kind: field_0,
            reason: field_1,
            reversed_at: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReversePayment {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "reversed_at", &self.reversed_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReversePayment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReversePayment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
