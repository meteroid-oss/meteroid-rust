// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DuplicateQuote {
    /// The new draft's customer (its id or its external id); the quote's when left out. Another
    /// customer's draft has no recipients.
    pub customer: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DuplicateQuote {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `customer`.
    #[must_use]
    pub fn customer(mut self, customer: impl Into<String>) -> Self {
        self.customer = Some(Some(customer.into()));
        self
    }

    /// Sends `customer` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer(mut self) -> Self {
        self.customer = Some(None);
        self
    }
}

impl crate::models::codec::Decode for DuplicateQuote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("customer")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DuplicateQuote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "customer", &self.customer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DuplicateQuote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DuplicateQuote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
