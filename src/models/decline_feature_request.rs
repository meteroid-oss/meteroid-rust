// this file is @generated
use super::notify_customer::NotifyCustomer;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeclineFeatureRequest {
    /// An internal note, never shown to the customer.
    pub note: Option<Option<String>>,

    pub notify_customer: Option<Option<NotifyCustomer>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DeclineFeatureRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            note: None,
            notify_customer: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `note`.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(Some(note.into()));
        self
    }

    /// Sends `note` as `null`, clearing it.
    #[must_use]
    pub fn clear_note(mut self) -> Self {
        self.note = Some(None);
        self
    }

    /// Sets `notify_customer`.
    #[must_use]
    pub fn notify_customer(mut self, notify_customer: impl Into<NotifyCustomer>) -> Self {
        self.notify_customer = Some(Some(notify_customer.into()));
        self
    }

    /// Sends `notify_customer` as `null`, clearing it.
    #[must_use]
    pub fn clear_notify_customer(mut self) -> Self {
        self.notify_customer = Some(None);
        self
    }
}

impl crate::models::codec::Decode for DeclineFeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("note")?;
        let field_1 = fields.nullable("notify_customer")?;
        let rest = fields.rest()?;
        Ok(Self {
            note: field_0,
            notify_customer: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DeclineFeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "note", &self.note)?;
        crate::models::codec::put_some(out, "notify_customer", &self.notify_customer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DeclineFeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DeclineFeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
