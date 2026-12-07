// this file is @generated
use super::presented_retention_offer::PresentedRetentionOffer;

/// The reason recorded.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct CancellationReasonRecorded {
    /// Show it, then accept it or confirm the cancellation. Without one, confirm.
    pub retention_offer: Option<PresentedRetentionOffer>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellationReasonRecorded {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            retention_offer: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellationReasonRecorded {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("retention_offer")?;
        let rest = fields.rest()?;
        Ok(Self {
            retention_offer: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellationReasonRecorded {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "retention_offer", &self.retention_offer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellationReasonRecorded {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellationReasonRecorded {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
