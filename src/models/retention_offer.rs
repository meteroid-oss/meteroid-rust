// this file is @generated
use super::retention_offer_kind::RetentionOfferKind;

/// An offer of the cancel flow, as the customer was shown it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionOffer {
    pub kind: RetentionOfferKind,

    pub title: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(kind: impl Into<RetentionOfferKind>) -> Self {
        Self {
            kind: kind.into(),
            title: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("kind")?;
        let field_1 = fields.optional("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            kind: field_0,
            title: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
