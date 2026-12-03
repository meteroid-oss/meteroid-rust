// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CancelSubscriptionRequest {
    /// If not provided, the cancellation will be effective at the end of the current billing or committed period.
    pub effective_date: Option<Option<chrono::NaiveDate>>,

    pub reason: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancelSubscriptionRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            effective_date: None,
            reason: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `effective_date`.
    #[must_use]
    pub fn effective_date(mut self, effective_date: impl Into<chrono::NaiveDate>) -> Self {
        self.effective_date = Some(Some(effective_date.into()));
        self
    }

    /// Sends `effective_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_effective_date(mut self) -> Self {
        self.effective_date = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CancelSubscriptionRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("effective_date")?;
        let field_1 = fields.nullable("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_date: field_0,
            reason: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancelSubscriptionRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "effective_date", &self.effective_date)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancelSubscriptionRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancelSubscriptionRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
