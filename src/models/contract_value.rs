// this file is @generated

/// What the subscription the quote converts to is worth, in minor units, before tax and usage.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ContractValue {
    /// A year's worth of `total`.
    pub annual: i64,

    /// `total` with the minimum commitments' shortfalls at no usage.
    pub committed_total: i64,

    /// The months valued: the term, else at least the first year and the last phase's.
    pub months: i32,

    /// By phase of the price schedule; none for an open-ended last phase.
    pub phases: Vec<Option<i64>>,

    /// From its start to its end; absent when it has none.
    pub term_months: Option<i32>,

    pub total: i64,

    /// By contract year from the start; the last one may be partial.
    pub years: Vec<i64>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ContractValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        annual: i64,
        committed_total: i64,
        months: i32,
        phases: Vec<Option<i64>>,
        total: i64,
        years: Vec<i64>,
    ) -> Self {
        Self {
            annual,
            committed_total,
            months,
            phases,
            term_months: None,
            total,
            years,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ContractValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("annual")?;
        let field_1 = fields.required("committed_total")?;
        let field_2 = fields.required("months")?;
        let field_3 = fields.required("phases")?;
        let field_4 = fields.optional("term_months")?;
        let field_5 = fields.required("total")?;
        let field_6 = fields.required("years")?;
        let rest = fields.rest()?;
        Ok(Self {
            annual: field_0,
            committed_total: field_1,
            months: field_2,
            phases: field_3,
            term_months: field_4,
            total: field_5,
            years: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ContractValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("annual", &self.annual)?;
        out.put("committed_total", &self.committed_total)?;
        out.put("months", &self.months)?;
        out.put("phases", &self.phases)?;
        crate::models::codec::put_some(out, "term_months", &self.term_months)?;
        out.put("total", &self.total)?;
        out.put("years", &self.years)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ContractValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ContractValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
