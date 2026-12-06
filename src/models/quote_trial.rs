// this file is @generated
use super::quote_trial_at_end::QuoteTrialAtEnd;

/// The trial the subscription starts with: `days` free, with the features of `features_of`
/// (a plan, by code or id) when named.
#[derive(Clone, Debug, PartialEq)]
pub struct QuoteTrial {
    /// What its end does; `convert` when left out.
    pub at_end: Option<QuoteTrialAtEnd>,

    /// 1 to 3650.
    pub days: i32,

    pub features_of: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteTrial {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(days: i32) -> Self {
        Self {
            at_end: None,
            days,
            features_of: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `at_end`.
    #[must_use]
    pub fn at_end(mut self, at_end: impl Into<QuoteTrialAtEnd>) -> Self {
        self.at_end = Some(at_end.into());
        self
    }

    /// Sets `features_of`.
    #[must_use]
    pub fn features_of(mut self, features_of: impl Into<String>) -> Self {
        self.features_of = Some(features_of.into());
        self
    }
}

impl crate::models::codec::Decode for QuoteTrial {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("at_end")?;
        let field_1 = fields.required("days")?;
        let field_2 = fields.optional("features_of")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_end: field_0,
            days: field_1,
            features_of: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteTrial {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        out.put("days", &self.days)?;
        crate::models::codec::put_some(out, "features_of", &self.features_of)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteTrial {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteTrial {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
