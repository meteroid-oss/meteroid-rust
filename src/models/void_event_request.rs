// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoidEventRequest {
    /// External customer alias of the event. Set this or `customer_id`.
    pub customer_alias: Option<Option<String>>,

    /// Meteroid customer ID of the event. Set this or `customer_alias`.
    pub customer_id: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl VoidEventRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer_alias: None,
            customer_id: None,
            extra: serde_json::Map::new(),
        }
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

impl crate::models::codec::Decode for VoidEventRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("customer_alias")?;
        let field_1 = fields.nullable("customer_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_alias: field_0,
            customer_id: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for VoidEventRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "customer_alias", &self.customer_alias)?;
        crate::models::codec::put_some(out, "customer_id", &self.customer_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for VoidEventRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for VoidEventRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
