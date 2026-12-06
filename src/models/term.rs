// this file is @generated
use super::term_cancellation::TermCancellation;

/// The contract term: where it ends and whether it renews.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Term {
    pub auto_renew: bool,

    /// When it may be cancelled before the term ends: `anytime`, `at_term_end` (a lock-in,
    /// ended earlier only with `end_term_early` on `POST …/cancel`), or `with_fee`.
    pub cancellation: TermCancellation,

    /// The last day an opt-out is taken.
    pub notice_cutoff: chrono::NaiveDate,

    pub notice_days: i32,

    pub renewal_months: i32,

    pub term_end: chrono::NaiveDate,

    pub uplift_percent: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Term {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        auto_renew: bool,
        cancellation: impl Into<TermCancellation>,
        notice_cutoff: chrono::NaiveDate,
        notice_days: i32,
        renewal_months: i32,
        term_end: chrono::NaiveDate,
    ) -> Self {
        Self {
            auto_renew,
            cancellation: cancellation.into(),
            notice_cutoff,
            notice_days,
            renewal_months,
            term_end,
            uplift_percent: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Term {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_renew")?;
        let field_1 = fields.required("cancellation")?;
        let field_2 = fields.required("notice_cutoff")?;
        let field_3 = fields.required("notice_days")?;
        let field_4 = fields.required("renewal_months")?;
        let field_5 = fields.required("term_end")?;
        let field_6 = fields.optional("uplift_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_renew: field_0,
            cancellation: field_1,
            notice_cutoff: field_2,
            notice_days: field_3,
            renewal_months: field_4,
            term_end: field_5,
            uplift_percent: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Term {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_renew", &self.auto_renew)?;
        out.put("cancellation", &self.cancellation)?;
        out.put("notice_cutoff", &self.notice_cutoff)?;
        out.put("notice_days", &self.notice_days)?;
        out.put("renewal_months", &self.renewal_months)?;
        out.put("term_end", &self.term_end)?;
        out.put("uplift_percent", &self.uplift_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Term {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Term {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
