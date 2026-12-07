// this file is @generated
use super::{
    feature_request_grant_input::FeatureRequestGrantInput, notify_customer::NotifyCustomer,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AcceptFeatureRequest {
    /// The overrides to grant. Left out, every feature as asked (a plan, an add-on or a product
    /// asked for is handled outside the request); `[]` grants none (an upgrade answers it).
    pub grants: Option<Option<Vec<FeatureRequestGrantInput>>>,

    /// An internal note, never shown to the customer.
    pub note: Option<Option<String>>,

    pub notify_customer: Option<Option<NotifyCustomer>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AcceptFeatureRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            grants: None,
            note: None,
            notify_customer: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `grants`.
    #[must_use]
    pub fn grants(mut self, grants: impl Into<Vec<FeatureRequestGrantInput>>) -> Self {
        self.grants = Some(Some(grants.into()));
        self
    }

    /// Sends `grants` as `null`, clearing it.
    #[must_use]
    pub fn clear_grants(mut self) -> Self {
        self.grants = Some(None);
        self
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

impl crate::models::codec::Decode for AcceptFeatureRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("grants")?;
        let field_1 = fields.nullable("note")?;
        let field_2 = fields.nullable("notify_customer")?;
        let rest = fields.rest()?;
        Ok(Self {
            grants: field_0,
            note: field_1,
            notify_customer: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AcceptFeatureRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "grants", &self.grants)?;
        crate::models::codec::put_some(out, "note", &self.note)?;
        crate::models::codec::put_some(out, "notify_customer", &self.notify_customer)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AcceptFeatureRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AcceptFeatureRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
