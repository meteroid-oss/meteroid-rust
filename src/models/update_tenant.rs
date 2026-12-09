// this file is @generated

/// A JSON merge patch of the tenant.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateTenant {
    /// Replaced whole (ISO 4217, at least one). A currency removed is refused to new customers,
    /// plans and invoices; what is already in it keeps it.
    pub available_currencies: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateTenant {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            available_currencies: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `available_currencies`.
    #[must_use]
    pub fn available_currencies(mut self, available_currencies: impl Into<Vec<String>>) -> Self {
        self.available_currencies = Some(Some(available_currencies.into()));
        self
    }

    /// Sends `available_currencies` as `null`, clearing it.
    #[must_use]
    pub fn clear_available_currencies(mut self) -> Self {
        self.available_currencies = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateTenant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("available_currencies")?;
        let rest = fields.rest()?;
        Ok(Self {
            available_currencies: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateTenant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "available_currencies", &self.available_currencies)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateTenant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateTenant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
