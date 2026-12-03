// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BillingConfig {
    pub billing_cycles: Option<Option<i32>>,

    pub net_terms: Option<i32>,

    pub period_start_day: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BillingConfig {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            billing_cycles: None,
            net_terms: None,
            period_start_day: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `billing_cycles`.
    #[must_use]
    pub fn billing_cycles(mut self, billing_cycles: impl Into<i32>) -> Self {
        self.billing_cycles = Some(Some(billing_cycles.into()));
        self
    }

    /// Sends `billing_cycles` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_cycles(mut self) -> Self {
        self.billing_cycles = Some(None);
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(net_terms.into());
        self
    }

    /// Sets `period_start_day`.
    #[must_use]
    pub fn period_start_day(mut self, period_start_day: impl Into<i32>) -> Self {
        self.period_start_day = Some(Some(period_start_day.into()));
        self
    }

    /// Sends `period_start_day` as `null`, clearing it.
    #[must_use]
    pub fn clear_period_start_day(mut self) -> Self {
        self.period_start_day = Some(None);
        self
    }
}

impl crate::models::codec::Decode for BillingConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("billing_cycles")?;
        let field_1 = fields.optional("net_terms")?;
        let field_2 = fields.nullable("period_start_day")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_cycles: field_0,
            net_terms: field_1,
            period_start_day: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BillingConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "billing_cycles", &self.billing_cycles)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "period_start_day", &self.period_start_day)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BillingConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BillingConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
