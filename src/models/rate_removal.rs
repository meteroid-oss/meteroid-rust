// this file is @generated

/// A key to remove from the batch's day: its usage is then rated by the other keys it matches,
/// or is unmatched. Its rates scheduled after that day are withdrawn.
#[derive(Clone, Debug, PartialEq)]
pub struct RateRemoval {
    /// The currency it is removed in, on a money card; left out on a credit unit card.
    pub currency: Option<Option<String>>,

    /// The key as its rates were set.
    pub key: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateRemoval {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: Vec<String>) -> Self {
        Self {
            currency: None,
            key,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RateRemoval {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("currency")?;
        let field_1 = fields.required("key")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            key: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateRemoval {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("key", &self.key)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateRemoval {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateRemoval {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
