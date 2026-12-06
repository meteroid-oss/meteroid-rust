// this file is @generated
use super::segment_context::SegmentContext;

/// A Segment `track` event; any other field Segment sends is ignored.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentTrackEvent {
    /// Segment's context: only its `groupId` is read.
    pub context: Option<Option<SegmentContext>>,

    /// The event's name, as written in Segment: the event code metrics read.
    pub event: String,

    /// A group id mapped to the top level, read before `context.groupId`.
    pub group_id: Option<Option<String>>,

    /// Segment's id of the message: the event's `event_id`, so Segment's retries count once.
    pub message_id: String,

    /// Nested objects are flattened to dotted keys (`plan.tier`), arrays kept as JSON text, nulls
    /// dropped.
    pub properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// RFC 3339; the time it is received when left out.
    pub timestamp: Option<Option<String>>,

    /// `track`, when sent.
    pub r#type: Option<Option<String>>,

    /// The user: the customer's alias with `customer=user`.
    pub user_id: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SegmentTrackEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(event: impl Into<String>, message_id: impl Into<String>) -> Self {
        Self {
            context: None,
            event: event.into(),
            group_id: None,
            message_id: message_id.into(),
            properties: None,
            timestamp: None,
            r#type: None,
            user_id: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `context`.
    #[must_use]
    pub fn context(mut self, context: impl Into<SegmentContext>) -> Self {
        self.context = Some(Some(context.into()));
        self
    }

    /// Sends `context` as `null`, clearing it.
    #[must_use]
    pub fn clear_context(mut self) -> Self {
        self.context = Some(None);
        self
    }

    /// Sets `group_id`.
    #[must_use]
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = Some(Some(group_id.into()));
        self
    }

    /// Sends `group_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_group_id(mut self) -> Self {
        self.group_id = Some(None);
        self
    }

    /// Sets `properties`.
    #[must_use]
    pub fn properties(
        mut self,
        properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.properties = Some(Some(properties.into()));
        self
    }

    /// Sends `properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_properties(mut self) -> Self {
        self.properties = Some(None);
        self
    }

    /// Sets `timestamp`.
    #[must_use]
    pub fn timestamp(mut self, timestamp: impl Into<String>) -> Self {
        self.timestamp = Some(Some(timestamp.into()));
        self
    }

    /// Sends `timestamp` as `null`, clearing it.
    #[must_use]
    pub fn clear_timestamp(mut self) -> Self {
        self.timestamp = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<String>) -> Self {
        self.r#type = Some(Some(r#type.into()));
        self
    }

    /// Sends `type` as `null`, clearing it.
    #[must_use]
    pub fn clear_type(mut self) -> Self {
        self.r#type = Some(None);
        self
    }

    /// Sets `user_id`.
    #[must_use]
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(Some(user_id.into()));
        self
    }

    /// Sends `user_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_user_id(mut self) -> Self {
        self.user_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SegmentTrackEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("context")?;
        let field_1 = fields.required("event")?;
        let field_2 = fields.nullable("groupId")?;
        let field_3 = fields.required("messageId")?;
        let field_4 = fields.nullable("properties")?;
        let field_5 = fields.nullable("timestamp")?;
        let field_6 = fields.nullable("type")?;
        let field_7 = fields.nullable("userId")?;
        let rest = fields.rest()?;
        Ok(Self {
            context: field_0,
            event: field_1,
            group_id: field_2,
            message_id: field_3,
            properties: field_4,
            timestamp: field_5,
            r#type: field_6,
            user_id: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SegmentTrackEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "context", &self.context)?;
        out.put("event", &self.event)?;
        crate::models::codec::put_some(out, "groupId", &self.group_id)?;
        out.put("messageId", &self.message_id)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::put_some(out, "timestamp", &self.timestamp)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::put_some(out, "userId", &self.user_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SegmentTrackEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SegmentTrackEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
