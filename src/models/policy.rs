// this file is @generated
use super::{at_limit::AtLimit, reset::Reset};

/// How a limit behaves: when its usage resets and what reaching it does. The feature holds it;
/// a `set` row may give one of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Policy {
    pub at_limit: AtLimit,

    /// `deny` only: how far past the limit usage is still allowed, a whole percent of the limit
    /// (`"10"`); `"0"` when left out.
    pub grace_percent: Option<rust_decimal::Decimal>,

    /// When the usage counted against the limit starts again from zero. A limit your app counts
    /// never resets. `billing_cycle` follows the subscription; with none, each calendar month.
    pub resets: Reset,

    /// Whole percents of the limit at which an alert is sent (`["80", "100"]`), at most 10.
    pub threshold_percents: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Policy {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(at_limit: impl Into<AtLimit>, resets: impl Into<Reset>) -> Self {
        Self {
            at_limit: at_limit.into(),
            grace_percent: None,
            resets: resets.into(),
            threshold_percents: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `grace_percent`.
    #[must_use]
    pub fn grace_percent(mut self, grace_percent: impl Into<rust_decimal::Decimal>) -> Self {
        self.grace_percent = Some(grace_percent.into());
        self
    }

    /// Sets `threshold_percents`.
    #[must_use]
    pub fn threshold_percents(mut self, threshold_percents: impl Into<Vec<String>>) -> Self {
        self.threshold_percents = Some(threshold_percents.into());
        self
    }
}

impl crate::models::codec::Decode for Policy {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("at_limit")?;
        let field_1 = fields.optional("grace_percent")?;
        let field_2 = fields.required("resets")?;
        let field_3 = fields.optional("threshold_percents")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_limit: field_0,
            grace_percent: field_1,
            resets: field_2,
            threshold_percents: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Policy {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("at_limit", &self.at_limit)?;
        crate::models::codec::put_some(out, "grace_percent", &self.grace_percent)?;
        out.put("resets", &self.resets)?;
        crate::models::codec::put_some(out, "threshold_percents", &self.threshold_percents)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Policy {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Policy {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
