// this file is @generated

/// Where the customer goes back to from the checkout selling a plan change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeCheckoutInput {
    /// On leaving without paying (http or https).
    pub cancel_url: Option<Option<String>>,

    /// After paying (http or https).
    pub success_url: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangeCheckoutInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            cancel_url: None,
            success_url: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cancel_url`.
    #[must_use]
    pub fn cancel_url(mut self, cancel_url: impl Into<String>) -> Self {
        self.cancel_url = Some(Some(cancel_url.into()));
        self
    }

    /// Sends `cancel_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_cancel_url(mut self) -> Self {
        self.cancel_url = Some(None);
        self
    }

    /// Sets `success_url`.
    #[must_use]
    pub fn success_url(mut self, success_url: impl Into<String>) -> Self {
        self.success_url = Some(Some(success_url.into()));
        self
    }

    /// Sends `success_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_success_url(mut self) -> Self {
        self.success_url = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ChangeCheckoutInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("cancel_url")?;
        let field_1 = fields.nullable("success_url")?;
        let rest = fields.rest()?;
        Ok(Self {
            cancel_url: field_0,
            success_url: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangeCheckoutInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cancel_url", &self.cancel_url)?;
        crate::models::codec::put_some(out, "success_url", &self.success_url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangeCheckoutInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangeCheckoutInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
