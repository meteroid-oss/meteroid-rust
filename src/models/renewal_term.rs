// this file is @generated

/// How the contract term renews.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RenewalTerm {
    pub auto_renew: bool,

    /// Days before the term's end an opt-out is still taken.
    pub notice_days: i32,

    pub renewal_months: i32,

    /// Percent added at the renewal to each fee priced by one amount.
    pub uplift_percent: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RenewalTerm {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(auto_renew: bool, notice_days: i32, renewal_months: i32) -> Self {
        Self {
            auto_renew,
            notice_days,
            renewal_months,
            uplift_percent: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RenewalTerm {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_renew")?;
        let field_1 = fields.required("notice_days")?;
        let field_2 = fields.required("renewal_months")?;
        let field_3 = fields.optional("uplift_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_renew: field_0,
            notice_days: field_1,
            renewal_months: field_2,
            uplift_percent: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RenewalTerm {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_renew", &self.auto_renew)?;
        out.put("notice_days", &self.notice_days)?;
        out.put("renewal_months", &self.renewal_months)?;
        crate::models::codec::put_some(out, "uplift_percent", &self.uplift_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RenewalTerm {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RenewalTerm {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
