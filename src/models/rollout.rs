// this file is @generated
use super::{
    plan_ref::PlanRef, rollout_counts::RolloutCounts, rollout_kind::RolloutKind,
    rollout_settings::RolloutSettings, rollout_status::RolloutStatus, rollout_total::RolloutTotal,
};

/// A price change carried to the live subscriptions of a plan's versions.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Rollout {
    pub counts: RolloutCounts,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The currencies it is limited to; empty: every currency.
    pub currencies: Vec<String>,

    pub finished_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The first and last dates a subscription moves on.
    pub first_date: Option<chrono::NaiveDate>,

    pub id: String,

    pub index_percent: Option<rust_decimal::Decimal>,

    pub kind: RolloutKind,

    pub last_date: Option<chrono::NaiveDate>,

    pub name: String,

    /// A plan move archiving its source plan when scheduled.
    pub retire_source: bool,

    /// Bumped by each edit of its settings, its subscriptions prepared again.
    pub revision: i32,

    pub scheduled_at: Option<chrono::DateTime<chrono::Utc>>,

    pub settings: RolloutSettings,

    /// The plan whose subscriptions move.
    pub source_plan: PlanRef,

    /// The versions whose subscriptions move; empty: every version but the target.
    pub source_versions: Vec<i32>,

    pub status: RolloutStatus,

    /// What a move moves to, at its version.
    pub target_plan: Option<PlanRef>,

    pub totals: Vec<RolloutTotal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Rollout {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        counts: RolloutCounts,
        created_at: chrono::DateTime<chrono::Utc>,
        currencies: Vec<String>,
        id: impl Into<String>,
        kind: impl Into<RolloutKind>,
        name: impl Into<String>,
        retire_source: bool,
        revision: i32,
        settings: RolloutSettings,
        source_plan: PlanRef,
        source_versions: Vec<i32>,
        status: impl Into<RolloutStatus>,
        totals: Vec<RolloutTotal>,
    ) -> Self {
        Self {
            counts,
            created_at,
            currencies,
            finished_at: None,
            first_date: None,
            id: id.into(),
            index_percent: None,
            kind: kind.into(),
            last_date: None,
            name: name.into(),
            retire_source,
            revision,
            scheduled_at: None,
            settings,
            source_plan,
            source_versions,
            status: status.into(),
            target_plan: None,
            totals,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Rollout {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("counts")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("currencies")?;
        let field_3 = fields.optional("finished_at")?;
        let field_4 = fields.optional("first_date")?;
        let field_5 = fields.required("id")?;
        let field_6 = fields.optional("index_percent")?;
        let field_7 = fields.required("kind")?;
        let field_8 = fields.optional("last_date")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.required("retire_source")?;
        let field_11 = fields.required("revision")?;
        let field_12 = fields.optional("scheduled_at")?;
        let field_13 = fields.required("settings")?;
        let field_14 = fields.required("source_plan")?;
        let field_15 = fields.required("source_versions")?;
        let field_16 = fields.required("status")?;
        let field_17 = fields.optional("target_plan")?;
        let field_18 = fields.required("totals")?;
        let rest = fields.rest()?;
        Ok(Self {
            counts: field_0,
            created_at: field_1,
            currencies: field_2,
            finished_at: field_3,
            first_date: field_4,
            id: field_5,
            index_percent: field_6,
            kind: field_7,
            last_date: field_8,
            name: field_9,
            retire_source: field_10,
            revision: field_11,
            scheduled_at: field_12,
            settings: field_13,
            source_plan: field_14,
            source_versions: field_15,
            status: field_16,
            target_plan: field_17,
            totals: field_18,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Rollout {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("counts", &self.counts)?;
        out.put("created_at", &self.created_at)?;
        out.put("currencies", &self.currencies)?;
        crate::models::codec::put_some(out, "finished_at", &self.finished_at)?;
        crate::models::codec::put_some(out, "first_date", &self.first_date)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "index_percent", &self.index_percent)?;
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "last_date", &self.last_date)?;
        out.put("name", &self.name)?;
        out.put("retire_source", &self.retire_source)?;
        out.put("revision", &self.revision)?;
        crate::models::codec::put_some(out, "scheduled_at", &self.scheduled_at)?;
        out.put("settings", &self.settings)?;
        out.put("source_plan", &self.source_plan)?;
        out.put("source_versions", &self.source_versions)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "target_plan", &self.target_plan)?;
        out.put("totals", &self.totals)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Rollout {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Rollout {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
