// this file is @generated

/// A catalog offer in place of the plan's: refused when the customer already had it.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedOffer {
    /// The offer, by code or id.
    pub offer: String,

    /// `offer`: names this variant of `SubscriptionOfferInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl NamedOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(offer: impl Into<String>) -> Self {
        Self {
            offer: offer.into(),
            r#type: "offer".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for NamedOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("offer")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            offer: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for NamedOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("offer", &self.offer)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for NamedOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for NamedOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
