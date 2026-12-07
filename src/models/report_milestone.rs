// this file is @generated

/// A milestone your product reports.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportMilestone {
    /// The code of one of your `reported` milestones.
    pub code: String,

    /// Kept with the stamp, for your own reconciliation.
    pub idempotency_key: Option<Option<String>>,

    /// When it happened (RFC 3339); now when left out. Not in the future.
    pub occurred_at: Option<Option<String>>,

    /// Kept with the stamp.
    pub properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReportMilestone {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            idempotency_key: None,
            occurred_at: None,
            properties: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `idempotency_key`.
    #[must_use]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(Some(idempotency_key.into()));
        self
    }

    /// Sends `idempotency_key` as `null`, clearing it.
    #[must_use]
    pub fn clear_idempotency_key(mut self) -> Self {
        self.idempotency_key = Some(None);
        self
    }

    /// Sets `occurred_at`.
    #[must_use]
    pub fn occurred_at(mut self, occurred_at: impl Into<String>) -> Self {
        self.occurred_at = Some(Some(occurred_at.into()));
        self
    }

    /// Sends `occurred_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_occurred_at(mut self) -> Self {
        self.occurred_at = Some(None);
        self
    }

    /// Sets `properties`.
    #[must_use]
    pub fn properties(
        mut self,
        properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.properties = Some(Some(properties.into()));
        self
    }

    /// Sends `properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_properties(mut self) -> Self {
        self.properties = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ReportMilestone {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.nullable("idempotency_key")?;
        let field_2 = fields.nullable("occurred_at")?;
        let field_3 = fields.nullable("properties")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            idempotency_key: field_1,
            occurred_at: field_2,
            properties: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReportMilestone {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "idempotency_key", &self.idempotency_key)?;
        crate::models::codec::put_some(out, "occurred_at", &self.occurred_at)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReportMilestone {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReportMilestone {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
