// this file is @generated
use super::{quote::Quote, signing_link::SigningLink};

/// A quote sent, with the signing link of each signer emailed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SentQuote {
    pub quote: Quote,

    pub signing_links: Vec<SigningLink>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SentQuote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quote: Quote, signing_links: Vec<SigningLink>) -> Self {
        Self {
            quote,
            signing_links,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SentQuote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("quote")?;
        let field_1 = fields.required("signing_links")?;
        let rest = fields.rest()?;
        Ok(Self {
            quote: field_0,
            signing_links: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SentQuote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("quote", &self.quote)?;
        out.put("signing_links", &self.signing_links)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SentQuote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SentQuote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
