// this file is @generated
use super::term_cancellation::TermCancellation;

/// The contract term the quote signs (Enterprise): its subscription ends `term_months` after its
/// start, and renews by `renewal_months` when `auto_renew`.
#[derive(Clone, Debug, PartialEq)]
pub struct QuoteTerm {
    /// True when left out.
    pub auto_renew: Option<bool>,

    /// When it may be cancelled before its term ends; `anytime` when left out.
    pub cancellation: Option<TermCancellation>,

    /// Days before a term's end an opt-out is still accepted, fewer than the term lasts
    /// (28 days a month of `term_months`); 0 when left out.
    pub notice_days: Option<i32>,

    /// Each renewal's length, 1 to 120; `term_months` when left out.
    pub renewal_months: Option<i32>,

    /// 1 to 120, a whole number of every period its charges bill on.
    pub term_months: i32,

    /// The price rise at each renewal, in percent.
    pub uplift_percent: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteTerm {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(term_months: i32) -> Self {
        Self {
            auto_renew: None,
            cancellation: None,
            notice_days: None,
            renewal_months: None,
            term_months,
            uplift_percent: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `auto_renew`.
    #[must_use]
    pub fn auto_renew(mut self, auto_renew: impl Into<bool>) -> Self {
        self.auto_renew = Some(auto_renew.into());
        self
    }

    /// Sets `cancellation`.
    #[must_use]
    pub fn cancellation(mut self, cancellation: impl Into<TermCancellation>) -> Self {
        self.cancellation = Some(cancellation.into());
        self
    }

    /// Sets `notice_days`.
    #[must_use]
    pub fn notice_days(mut self, notice_days: impl Into<i32>) -> Self {
        self.notice_days = Some(notice_days.into());
        self
    }

    /// Sets `renewal_months`.
    #[must_use]
    pub fn renewal_months(mut self, renewal_months: impl Into<i32>) -> Self {
        self.renewal_months = Some(renewal_months.into());
        self
    }

    /// Sets `uplift_percent`.
    #[must_use]
    pub fn uplift_percent(mut self, uplift_percent: impl Into<rust_decimal::Decimal>) -> Self {
        self.uplift_percent = Some(uplift_percent.into());
        self
    }
}

impl crate::models::codec::Decode for QuoteTerm {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("auto_renew")?;
        let field_1 = fields.optional("cancellation")?;
        let field_2 = fields.optional("notice_days")?;
        let field_3 = fields.optional("renewal_months")?;
        let field_4 = fields.required("term_months")?;
        let field_5 = fields.optional("uplift_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_renew: field_0,
            cancellation: field_1,
            notice_days: field_2,
            renewal_months: field_3,
            term_months: field_4,
            uplift_percent: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteTerm {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_renew", &self.auto_renew)?;
        crate::models::codec::put_some(out, "cancellation", &self.cancellation)?;
        crate::models::codec::put_some(out, "notice_days", &self.notice_days)?;
        crate::models::codec::put_some(out, "renewal_months", &self.renewal_months)?;
        out.put("term_months", &self.term_months)?;
        crate::models::codec::put_some(out, "uplift_percent", &self.uplift_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteTerm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteTerm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
