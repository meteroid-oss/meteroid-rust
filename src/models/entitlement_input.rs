// this file is @generated
use super::{
    change_actor::ChangeActor, default_reach::DefaultReach, entitlement_effect::EntitlementEffect,
    entitlement_id::EntitlementId, entitlement_owner::EntitlementOwner,
    entitlement_value::EntitlementValue, granted_credits::GrantedCredits, level_kind::LevelKind,
    policy::Policy,
};

/// A row written on its owner. A row read back can be sent as is: its read-only fields are
/// ignored.
#[derive(Clone, Debug, PartialEq)]
pub struct EntitlementInput {
    /// `{"<type>.<attribute>": [values]}`: the row applies only where each attribute holds one
    /// of its values.
    pub condition: Option<Option<std::collections::HashMap<String, Vec<String>>>>,

    /// Read-only: ignored.
    pub created_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Read-only: ignored.
    pub created_by: Option<Option<ChangeActor>>,

    /// Read-only: ignored. Credits are set on the credit charges.
    pub credits: Option<Option<GrantedCredits>>,

    /// Left out, the owner's usual one: `set` on a feature's defaults, a plan version and a
    /// subscription; `add` on an add-on bought in several instances, `raise_to` on another
    /// add-on and on a customer override.
    pub effect: Option<Option<EntitlementEffect>>,

    /// The feature, by code or id.
    pub feature: String,

    /// Read-only: ignored.
    pub id: Option<Option<EntitlementId>>,

    /// Left out, the feature's level: per resource of its `applies_per` type, else the customer.
    /// Set it for a value at another level, e.g. a cap across all sites on a feature per site;
    /// an on/off feature takes none.
    pub level: Option<Option<LevelKind>>,

    /// Read-only: ignored.
    pub owner: Option<Option<EntitlementOwner>>,

    /// A limit's `set` row only.
    pub policy: Option<Option<Policy>>,

    /// A feature's default row only: who it reaches. Left out, `held`.
    pub reach: Option<Option<DefaultReach>>,

    /// Why the row is written, kept with it; 4,096 characters at most.
    pub reason: Option<Option<String>>,

    /// With `level: resource_type`: the type, by code or id.
    pub resource_type: Option<Option<String>>,

    /// Read-only: ignored.
    pub revoked_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Read-only: ignored.
    pub revoked_by: Option<Option<String>>,

    /// Read-only: ignored.
    pub updated_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// When the row starts applying; from its creation when left out.
    pub valid_from: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// When the row stops applying; it does not end when left out.
    pub valid_until: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// What the row gives the feature.
    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<String>, value: impl Into<EntitlementValue>) -> Self {
        Self {
            condition: None,
            created_at: None,
            created_by: None,
            credits: None,
            effect: None,
            feature: feature.into(),
            id: None,
            level: None,
            owner: None,
            policy: None,
            reach: None,
            reason: None,
            resource_type: None,
            revoked_at: None,
            revoked_by: None,
            updated_at: None,
            valid_from: None,
            valid_until: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `condition`.
    #[must_use]
    pub fn condition(
        mut self,
        condition: impl Into<std::collections::HashMap<String, Vec<String>>>,
    ) -> Self {
        self.condition = Some(Some(condition.into()));
        self
    }

    /// Sends `condition` as `null`, clearing it.
    #[must_use]
    pub fn clear_condition(mut self) -> Self {
        self.condition = Some(None);
        self
    }

    /// Sets `created_at`.
    #[must_use]
    pub fn created_at(mut self, created_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.created_at = Some(Some(created_at.into()));
        self
    }

    /// Sends `created_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_created_at(mut self) -> Self {
        self.created_at = Some(None);
        self
    }

    /// Sets `created_by`.
    #[must_use]
    pub fn created_by(mut self, created_by: impl Into<ChangeActor>) -> Self {
        self.created_by = Some(Some(created_by.into()));
        self
    }

    /// Sends `created_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_created_by(mut self) -> Self {
        self.created_by = Some(None);
        self
    }

    /// Sets `credits`.
    #[must_use]
    pub fn credits(mut self, credits: impl Into<GrantedCredits>) -> Self {
        self.credits = Some(Some(credits.into()));
        self
    }

    /// Sends `credits` as `null`, clearing it.
    #[must_use]
    pub fn clear_credits(mut self) -> Self {
        self.credits = Some(None);
        self
    }

    /// Sets `effect`.
    #[must_use]
    pub fn effect(mut self, effect: impl Into<EntitlementEffect>) -> Self {
        self.effect = Some(Some(effect.into()));
        self
    }

    /// Sends `effect` as `null`, clearing it.
    #[must_use]
    pub fn clear_effect(mut self) -> Self {
        self.effect = Some(None);
        self
    }

    /// Sets `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<EntitlementId>) -> Self {
        self.id = Some(Some(id.into()));
        self
    }

    /// Sends `id` as `null`, clearing it.
    #[must_use]
    pub fn clear_id(mut self) -> Self {
        self.id = Some(None);
        self
    }

    /// Sets `level`.
    #[must_use]
    pub fn level(mut self, level: impl Into<LevelKind>) -> Self {
        self.level = Some(Some(level.into()));
        self
    }

    /// Sends `level` as `null`, clearing it.
    #[must_use]
    pub fn clear_level(mut self) -> Self {
        self.level = Some(None);
        self
    }

    /// Sets `owner`.
    #[must_use]
    pub fn owner(mut self, owner: impl Into<EntitlementOwner>) -> Self {
        self.owner = Some(Some(owner.into()));
        self
    }

    /// Sends `owner` as `null`, clearing it.
    #[must_use]
    pub fn clear_owner(mut self) -> Self {
        self.owner = Some(None);
        self
    }

    /// Sets `policy`.
    #[must_use]
    pub fn policy(mut self, policy: impl Into<Policy>) -> Self {
        self.policy = Some(Some(policy.into()));
        self
    }

    /// Sends `policy` as `null`, clearing it.
    #[must_use]
    pub fn clear_policy(mut self) -> Self {
        self.policy = Some(None);
        self
    }

    /// Sets `reach`.
    #[must_use]
    pub fn reach(mut self, reach: impl Into<DefaultReach>) -> Self {
        self.reach = Some(Some(reach.into()));
        self
    }

    /// Sends `reach` as `null`, clearing it.
    #[must_use]
    pub fn clear_reach(mut self) -> Self {
        self.reach = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }

    /// Sets `resource_type`.
    #[must_use]
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(Some(resource_type.into()));
        self
    }

    /// Sends `resource_type` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource_type(mut self) -> Self {
        self.resource_type = Some(None);
        self
    }

    /// Sets `revoked_at`.
    #[must_use]
    pub fn revoked_at(mut self, revoked_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.revoked_at = Some(Some(revoked_at.into()));
        self
    }

    /// Sends `revoked_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_revoked_at(mut self) -> Self {
        self.revoked_at = Some(None);
        self
    }

    /// Sets `revoked_by`.
    #[must_use]
    pub fn revoked_by(mut self, revoked_by: impl Into<String>) -> Self {
        self.revoked_by = Some(Some(revoked_by.into()));
        self
    }

    /// Sends `revoked_by` as `null`, clearing it.
    #[must_use]
    pub fn clear_revoked_by(mut self) -> Self {
        self.revoked_by = Some(None);
        self
    }

    /// Sets `updated_at`.
    #[must_use]
    pub fn updated_at(mut self, updated_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.updated_at = Some(Some(updated_at.into()));
        self
    }

    /// Sends `updated_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_updated_at(mut self) -> Self {
        self.updated_at = Some(None);
        self
    }

    /// Sets `valid_from`.
    #[must_use]
    pub fn valid_from(mut self, valid_from: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_from = Some(Some(valid_from.into()));
        self
    }

    /// Sends `valid_from` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_from(mut self) -> Self {
        self.valid_from = Some(None);
        self
    }

    /// Sets `valid_until`.
    #[must_use]
    pub fn valid_until(mut self, valid_until: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.valid_until = Some(Some(valid_until.into()));
        self
    }

    /// Sends `valid_until` as `null`, clearing it.
    #[must_use]
    pub fn clear_valid_until(mut self) -> Self {
        self.valid_until = Some(None);
        self
    }
}

impl crate::models::codec::Decode for EntitlementInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("condition")?;
        let field_1 = fields.nullable("created_at")?;
        let field_2 = fields.nullable("created_by")?;
        let field_3 = fields.nullable("credits")?;
        let field_4 = fields.nullable("effect")?;
        let field_5 = fields.required("feature")?;
        let field_6 = fields.nullable("id")?;
        let field_7 = fields.nullable("level")?;
        let field_8 = fields.nullable("owner")?;
        let field_9 = fields.nullable("policy")?;
        let field_10 = fields.nullable("reach")?;
        let field_11 = fields.nullable("reason")?;
        let field_12 = fields.nullable("resource_type")?;
        let field_13 = fields.nullable("revoked_at")?;
        let field_14 = fields.nullable("revoked_by")?;
        let field_15 = fields.nullable("updated_at")?;
        let field_16 = fields.nullable("valid_from")?;
        let field_17 = fields.nullable("valid_until")?;
        let field_18 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            created_at: field_1,
            created_by: field_2,
            credits: field_3,
            effect: field_4,
            feature: field_5,
            id: field_6,
            level: field_7,
            owner: field_8,
            policy: field_9,
            reach: field_10,
            reason: field_11,
            resource_type: field_12,
            revoked_at: field_13,
            revoked_by: field_14,
            updated_at: field_15,
            valid_from: field_16,
            valid_until: field_17,
            value: field_18,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        crate::models::codec::put_some(out, "created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "created_by", &self.created_by)?;
        crate::models::codec::put_some(out, "credits", &self.credits)?;
        crate::models::codec::put_some(out, "effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        crate::models::codec::put_some(out, "owner", &self.owner)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "reach", &self.reach)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        crate::models::codec::put_some(out, "revoked_at", &self.revoked_at)?;
        crate::models::codec::put_some(out, "revoked_by", &self.revoked_by)?;
        crate::models::codec::put_some(out, "updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
