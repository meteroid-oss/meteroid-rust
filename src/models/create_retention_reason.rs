// this file is @generated

/// A reason, last in the flow; 20 live at most.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateRetentionReason {
    /// 1 to 120 characters.
    pub label: String,

    /// A live retention offer, by its id (`rofr_…`); none: the customer confirms the cancellation.
    pub offer: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateRetentionReason {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            offer: None,
            extra: serde_json::Map::new(),
        }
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

impl crate::models::codec::Decode for CreateRetentionReason {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("label")?;
        let field_1 = fields.nullable("offer")?;
        let rest = fields.rest()?;
        Ok(Self {
            label: field_0,
            offer: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateRetentionReason {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("label", &self.label)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateRetentionReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateRetentionReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
