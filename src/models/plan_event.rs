// this file is @generated
use super::{
    event_id::EventId, event_type::EventType, plan_id::PlanId, plan_status_enum::PlanStatusEnum,
    plan_type_enum::PlanTypeEnum,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanEvent {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: String,

    pub description: Option<String>,

    pub name: String,

    pub plan_id: PlanId,

    pub plan_type: PlanTypeEnum,

    pub status: PlanStatusEnum,

    pub version: i32,

    pub id: EventId,

    pub timestamp: chrono::DateTime<chrono::Utc>,

    pub r#type: EventType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanEvent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        name: impl Into<String>,
        plan_id: impl Into<PlanId>,
        plan_type: impl Into<PlanTypeEnum>,
        status: impl Into<PlanStatusEnum>,
        version: i32,
        id: impl Into<EventId>,
        timestamp: chrono::DateTime<chrono::Utc>,
        r#type: impl Into<EventType>,
    ) -> Self {
        Self {
            created_at,
            currency: currency.into(),
            description: None,
            name: name.into(),
            plan_id: plan_id.into(),
            plan_type: plan_type.into(),
            status: status.into(),
            version,
            id: id.into(),
            timestamp,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanEvent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.optional("description")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("plan_id")?;
        let field_5 = fields.required("plan_type")?;
        let field_6 = fields.required("status")?;
        let field_7 = fields.required("version")?;
        let field_8 = fields.required("id")?;
        let field_9 = fields.required("timestamp")?;
        let field_10 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            currency: field_1,
            description: field_2,
            name: field_3,
            plan_id: field_4,
            plan_type: field_5,
            status: field_6,
            version: field_7,
            id: field_8,
            timestamp: field_9,
            r#type: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanEvent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("name", &self.name)?;
        out.put("plan_id", &self.plan_id)?;
        out.put("plan_type", &self.plan_type)?;
        out.put("status", &self.status)?;
        out.put("version", &self.version)?;
        out.put("id", &self.id)?;
        out.put("timestamp", &self.timestamp)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanEvent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanEvent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
