// this file is @generated
use super::{retention_offer_id::RetentionOfferId, retention_reason_id::RetentionReasonId};

/// A reason the cancel flow asks a customer leaving, and the offer it makes for it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RetentionReason {
    pub archived: bool,

    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: RetentionReasonId,

    pub label: String,

    /// The offer made for it; none: the customer confirms the cancellation.
    pub offer: Option<RetentionOfferId>,

    /// Its place in the flow, 0 first.
    pub position: i32,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionReason {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<RetentionReasonId>,
        label: impl Into<String>,
        position: i32,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            archived,
            archived_at: None,
            created_at,
            id: id.into(),
            label: label.into(),
            offer: None,
            position,
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionReason {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.optional("archived_at")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("label")?;
        let field_5 = fields.optional("offer")?;
        let field_6 = fields.required("position")?;
        let field_7 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            archived_at: field_1,
            created_at: field_2,
            id: field_3,
            label: field_4,
            offer: field_5,
            position: field_6,
            updated_at: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionReason {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("archived_at", &self.archived_at)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        out.put("offer", &self.offer)?;
        out.put("position", &self.position)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionReason {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionReason {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
