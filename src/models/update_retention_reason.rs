// this file is @generated

/// A merge patch of a reason: a field left out is unchanged, `offer: null` makes none.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateRetentionReason {
    pub label: Option<Option<String>>,

    pub offer: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateRetentionReason {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            label: None,
            offer: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Some(label.into()));
        self
    }

    /// Sends `label` as `null`, clearing it.
    #[must_use]
    pub fn clear_label(mut self) -> Self {
        self.label = Some(None);
        self
    }

    /// Sets `offer`.
    #[must_use]
    pub fn offer(mut self, offer: impl Into<String>) -> Self {
        self.offer = Some(Some(offer.into()));
        self
    }

    /// Sends `offer` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer(mut self) -> Self {
        self.offer = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateRetentionReason {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("label")?;
        let field_1 = fields.nullable("offer")?;
        let rest = fields.rest()?;
        Ok(Self {
            label: field_0,
            offer: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateRetentionReason {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "label", &self.label)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateRetentionReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateRetentionReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
