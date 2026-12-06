// this file is @generated
use super::{
    change_actor::ChangeActor, entity_activity_id::EntityActivityId, rate::Rate,
    rate_card_change_kind::RateCardChangeKind, rate_change::RateChange,
};

/// One change of a rate card, from its activity.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RateCardChange {
    pub actor: ChangeActor,

    /// The day a batch takes effect.
    pub effective_from: Option<chrono::NaiveDate>,

    pub id: EntityActivityId,

    pub kind: RateCardChangeKind,

    pub occurred_at: chrono::DateTime<chrono::Utc>,

    /// What a batch changed.
    pub rates: Option<Vec<RateChange>>,

    /// Scheduled rates a batch withdrew before their day.
    pub withdrawn: Option<Vec<Rate>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateCardChange {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        actor: ChangeActor,
        id: impl Into<EntityActivityId>,
        kind: impl Into<RateCardChangeKind>,
        occurred_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            actor,
            effective_from: None,
            id: id.into(),
            kind: kind.into(),
            occurred_at,
            rates: None,
            withdrawn: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RateCardChange {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("actor")?;
        let field_1 = fields.optional("effective_from")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("kind")?;
        let field_4 = fields.required("occurred_at")?;
        let field_5 = fields.optional("rates")?;
        let field_6 = fields.optional("withdrawn")?;
        let rest = fields.rest()?;
        Ok(Self {
            actor: field_0,
            effective_from: field_1,
            id: field_2,
            kind: field_3,
            occurred_at: field_4,
            rates: field_5,
            withdrawn: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateCardChange {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("actor", &self.actor)?;
        crate::models::codec::put_some(out, "effective_from", &self.effective_from)?;
        out.put("id", &self.id)?;
        out.put("kind", &self.kind)?;
        out.put("occurred_at", &self.occurred_at)?;
        crate::models::codec::put_some(out, "rates", &self.rates)?;
        crate::models::codec::put_some(out, "withdrawn", &self.withdrawn)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateCardChange {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateCardChange {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
