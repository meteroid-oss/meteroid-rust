// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct AmendEventRequest {
    /// Allow a timestamp more than 1 day in the past. Defaults to `false`.
    pub allow_backfilling: Option<Option<bool>>,

    /// External customer alias of the event. Set this or `customer_id`.
    pub customer_alias: Option<Option<String>>,

    /// Meteroid customer ID of the event. Set this or `customer_alias`.
    pub customer_id: Option<Option<String>>,

    /// The corrected properties. They replace the stored ones.
    pub properties: std::collections::HashMap<String, String>,

    /// RFC 3339 timestamp of the corrected event.
    /// Must be between 24 hours ago and 1 hour from now. Set `allow_backfilling` to remove the past limit.
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AmendEventRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        properties: std::collections::HashMap<String, String>,
        timestamp: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            allow_backfilling: None,
            customer_alias: None,
            customer_id: None,
            properties,
            timestamp,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `allow_backfilling`.
    #[must_use]
    pub fn allow_backfilling(mut self, allow_backfilling: impl Into<bool>) -> Self {
        self.allow_backfilling = Some(Some(allow_backfilling.into()));
        self
    }

    /// Sends `allow_backfilling` as `null`, clearing it.
    #[must_use]
    pub fn clear_allow_backfilling(mut self) -> Self {
        self.allow_backfilling = Some(None);
        self
    }

    /// Sets `customer_alias`.
    #[must_use]
    pub fn customer_alias(mut self, customer_alias: impl Into<String>) -> Self {
        self.customer_alias = Some(Some(customer_alias.into()));
        self
    }

    /// Sends `customer_alias` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer_alias(mut self) -> Self {
        self.customer_alias = Some(None);
        self
    }

    /// Sets `customer_id`.
    #[must_use]
    pub fn customer_id(mut self, customer_id: impl Into<String>) -> Self {
        self.customer_id = Some(Some(customer_id.into()));
        self
    }

    /// Sends `customer_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer_id(mut self) -> Self {
        self.customer_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for AmendEventRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("allow_backfilling")?;
        let field_1 = fields.nullable("customer_alias")?;
        let field_2 = fields.nullable("customer_id")?;
        let field_3 = fields.required("properties")?;
        let field_4 = fields.required("timestamp")?;
        let rest = fields.rest()?;
        Ok(Self {
            allow_backfilling: field_0,
            customer_alias: field_1,
            customer_id: field_2,
            properties: field_3,
            timestamp: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AmendEventRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "allow_backfilling", &self.allow_backfilling)?;
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        crate::models::codec::put_some(out, "customer_id", &self.customer_id)?;
        out.put("properties", &self.properties)?;
        out.put("timestamp", &self.timestamp)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AmendEventRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AmendEventRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
