// this file is @generated
use super::{
    quote_countersigner::QuoteCountersigner, quote_recipient::QuoteRecipient,
    signature_level::SignatureLevel,
};

/// Who signs the quote, and how.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuoteSigners {
    /// The seller's signers, after the customer (advanced quoting).
    pub countersigners: Option<Vec<QuoteCountersigner>>,

    /// `simple` when left out; `verified` needs advanced quoting.
    pub level: Option<SignatureLevel>,

    /// The customer's signers: more than one needs advanced quoting.
    pub recipients: Option<Vec<QuoteRecipient>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteSigners {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            countersigners: None,
            level: None,
            recipients: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `countersigners`.
    #[must_use]
    pub fn countersigners(mut self, countersigners: impl Into<Vec<QuoteCountersigner>>) -> Self {
        self.countersigners = Some(countersigners.into());
        self
    }

    /// Sets `level`.
    #[must_use]
    pub fn level(mut self, level: impl Into<SignatureLevel>) -> Self {
        self.level = Some(level.into());
        self
    }

    /// Sets `recipients`.
    #[must_use]
    pub fn recipients(mut self, recipients: impl Into<Vec<QuoteRecipient>>) -> Self {
        self.recipients = Some(recipients.into());
        self
    }
}

impl crate::models::codec::Decode for QuoteSigners {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("countersigners")?;
        let field_1 = fields.optional("level")?;
        let field_2 = fields.optional("recipients")?;
        let rest = fields.rest()?;
        Ok(Self {
            countersigners: field_0,
            level: field_1,
            recipients: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteSigners {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "countersigners", &self.countersigners)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "recipients", &self.recipients)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteSigners {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteSigners {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
