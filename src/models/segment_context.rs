// this file is @generated

/// The context of a Segment event: what Meteroid reads of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SegmentContext {
    /// The group (account) the event is for: the customer's alias by default.
    pub group_id: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SegmentContext {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            group_id: None,
            extra: serde_json::Map::new(),
        }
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
}

impl crate::models::codec::Decode for SegmentContext {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("groupId")?;
        let rest = fields.rest()?;
        Ok(Self {
            group_id: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SegmentContext {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "groupId", &self.group_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SegmentContext {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SegmentContext {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
