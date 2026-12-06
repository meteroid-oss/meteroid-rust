// this file is @generated
use super::cancellation_reason::CancellationReason;

/// The flow started for a subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CancellationSession {
    /// `false` when there is no flow to run for this subscription: cancel it directly.
    pub enabled: bool,

    /// The session (`rses_…`), when `enabled`.
    pub id: Option<String>,

    /// Empty when `enabled` is false.
    pub reasons: Vec<CancellationReason>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellationSession {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(enabled: bool, reasons: Vec<CancellationReason>) -> Self {
        Self {
            enabled,
            id: None,
            reasons,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellationSession {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("enabled")?;
        let field_1 = fields.optional("id")?;
        let field_2 = fields.required("reasons")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            id: field_1,
            reasons: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellationSession {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("enabled", &self.enabled)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        out.put("reasons", &self.reasons)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellationSession {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellationSession {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
