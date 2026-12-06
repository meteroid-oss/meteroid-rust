// this file is @generated
use super::offer_once_per::OfferOncePer;

/// Who may be given the offer: its trial and every grant, once per what `once_per` says.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferEligibility {
    pub once_per: OfferOncePer,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferEligibility {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(once_per: impl Into<OfferOncePer>) -> Self {
        Self {
            once_per: once_per.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferEligibility {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("once_per")?;
        let rest = fields.rest()?;
        Ok(Self {
            once_per: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferEligibility {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("once_per", &self.once_per)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferEligibility {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferEligibility {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
