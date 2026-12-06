// this file is @generated
use super::term_cancellation::TermCancellation;

#[derive(Clone, Debug, PartialEq)]
pub struct TermInput {
    pub auto_renew: bool,

    /// When it may be cancelled before the term ends; the term's own when left out. A lock-in
    /// or an early-termination fee other than the term's needs full contract terms.
    pub cancellation: Option<Option<TermCancellation>>,

    /// Days before the term's end an opt-out is still taken, at most 366.
    pub notice_days: Option<i32>,

    /// Each renewal's length.
    pub renewal_months: Option<i32>,

    /// A renewal after today.
    pub term_end: chrono::NaiveDate,

    /// Prices raised by this percentage at each renewal.
    pub uplift_percent: Option<Option<rust_decimal::Decimal>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TermInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(auto_renew: bool, term_end: chrono::NaiveDate) -> Self {
        Self {
            auto_renew,
            cancellation: None,
            notice_days: None,
            renewal_months: None,
            term_end,
            uplift_percent: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cancellation`.
    #[must_use]
    pub fn cancellation(mut self, cancellation: impl Into<TermCancellation>) -> Self {
        self.cancellation = Some(Some(cancellation.into()));
        self
    }

    /// Sends `cancellation` as `null`, clearing it.
    #[must_use]
    pub fn clear_cancellation(mut self) -> Self {
        self.cancellation = Some(None);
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
        self.uplift_percent = Some(Some(uplift_percent.into()));
        self
    }

    /// Sends `uplift_percent` as `null`, clearing it.
    #[must_use]
    pub fn clear_uplift_percent(mut self) -> Self {
        self.uplift_percent = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TermInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_renew")?;
        let field_1 = fields.nullable("cancellation")?;
        let field_2 = fields.optional("notice_days")?;
        let field_3 = fields.optional("renewal_months")?;
        let field_4 = fields.required("term_end")?;
        let field_5 = fields.nullable("uplift_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_renew: field_0,
            cancellation: field_1,
            notice_days: field_2,
            renewal_months: field_3,
            term_end: field_4,
            uplift_percent: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TermInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_renew", &self.auto_renew)?;
        crate::models::codec::put_some(out, "cancellation", &self.cancellation)?;
        crate::models::codec::put_some(out, "notice_days", &self.notice_days)?;
        crate::models::codec::put_some(out, "renewal_months", &self.renewal_months)?;
        out.put("term_end", &self.term_end)?;
        crate::models::codec::put_some(out, "uplift_percent", &self.uplift_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TermInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TermInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
