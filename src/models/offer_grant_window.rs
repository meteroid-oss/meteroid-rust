// this file is @generated
use super::{duration_model::DurationModel, offer_grant_from::OfferGrantFrom};

/// When a grant applies on a subscription: from `from`, for `duration`. `invoices` is how the
/// grants of coupons made before durations in months read.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferGrantWindow {
    pub duration: DurationModel,

    pub from: OfferGrantFrom,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferGrantWindow {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(duration: impl Into<DurationModel>, from: impl Into<OfferGrantFrom>) -> Self {
        Self {
            duration: duration.into(),
            from: from.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferGrantWindow {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("duration")?;
        let field_1 = fields.required("from")?;
        let rest = fields.rest()?;
        Ok(Self {
            duration: field_0,
            from: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferGrantWindow {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("duration", &self.duration)?;
        out.put("from", &self.from)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferGrantWindow {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferGrantWindow {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
