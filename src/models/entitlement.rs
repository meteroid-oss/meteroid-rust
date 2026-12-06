// this file is @generated
use super::{
    change_actor::ChangeActor, default_reach::DefaultReach, entitlement_effect::EntitlementEffect,
    entitlement_id::EntitlementId, entitlement_owner::EntitlementOwner,
    entitlement_value::EntitlementValue, granted_credits::GrantedCredits, level_kind::LevelKind,
    policy::Policy, resource_ref::ResourceRef,
};

/// A value given to a feature by its owner (a plan version, an add-on, a subscription, a
/// customer override or the feature's defaults). Editing a row keeps its id: the edit becomes a
/// new version, and `GET /entitlements/{id}/history` lists them all.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Entitlement {
    /// `{"<type>.<attribute>": [values]}`: the row applies only where each attribute holds one
    /// of its values.
    pub condition: Option<std::collections::HashMap<String, Vec<String>>>,

    /// When the row was first written.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Who wrote this version; absent when it was not recorded.
    pub created_by: Option<ChangeActor>,

    /// A limit counted from credits, in a plan version's or an add-on's list: the credits its
    /// credit charges grant of the unit.
    pub credits: Option<GrantedCredits>,

    /// How the value combines with the rows before it.
    pub effect: EntitlementEffect,

    /// The feature, by code.
    pub feature: String,

    /// The row's id, kept by its edits.
    pub id: EntitlementId,

    /// Where the value applies. A row written without `level` reads at its feature's level
    /// (`applies_per`).
    pub level: LevelKind,

    /// What the row belongs to.
    pub owner: EntitlementOwner,

    /// A `set` row's own policy for its limit, in place of the feature's.
    pub policy: Option<Policy>,

    /// A feature's default row: who it reaches.
    pub reach: Option<DefaultReach>,

    /// Why the row was written, as its writer said.
    pub reason: Option<String>,

    /// A customer's override for one of its stored resources only.
    pub resource: Option<ResourceRef>,

    /// With `level: resource_type`: the type's code.
    pub resource_type: Option<String>,

    /// When this version stopped applying: replaced by an edit, or revoked.
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Who revoked it, when it was revoked rather than edited.
    pub revoked_by: Option<String>,

    /// When this version was written.
    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// When the row starts applying; absent: from its creation.
    pub valid_from: Option<chrono::DateTime<chrono::Utc>>,

    /// When the row stops applying; absent: it does not end.
    pub valid_until: Option<chrono::DateTime<chrono::Utc>>,

    /// What the row gives the feature.
    pub value: EntitlementValue,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Entitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        effect: impl Into<EntitlementEffect>,
        feature: impl Into<String>,
        id: impl Into<EntitlementId>,
        level: impl Into<LevelKind>,
        owner: EntitlementOwner,
        updated_at: chrono::DateTime<chrono::Utc>,
        value: impl Into<EntitlementValue>,
    ) -> Self {
        Self {
            condition: None,
            created_at,
            created_by: None,
            credits: None,
            effect: effect.into(),
            feature: feature.into(),
            id: id.into(),
            level: level.into(),
            owner,
            policy: None,
            reach: None,
            reason: None,
            resource: None,
            resource_type: None,
            revoked_at: None,
            revoked_by: None,
            updated_at,
            valid_from: None,
            valid_until: None,
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Entitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("condition")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.optional("created_by")?;
        let field_3 = fields.optional("credits")?;
        let field_4 = fields.required("effect")?;
        let field_5 = fields.required("feature")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("level")?;
        let field_8 = fields.required("owner")?;
        let field_9 = fields.optional("policy")?;
        let field_10 = fields.optional("reach")?;
        let field_11 = fields.optional("reason")?;
        let field_12 = fields.optional("resource")?;
        let field_13 = fields.optional("resource_type")?;
        let field_14 = fields.optional("revoked_at")?;
        let field_15 = fields.optional("revoked_by")?;
        let field_16 = fields.required("updated_at")?;
        let field_17 = fields.optional("valid_from")?;
        let field_18 = fields.optional("valid_until")?;
        let field_19 = fields.required("value")?;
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
            resource: field_12,
            resource_type: field_13,
            revoked_at: field_14,
            revoked_by: field_15,
            updated_at: field_16,
            valid_from: field_17,
            valid_until: field_18,
            value: field_19,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Entitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "condition", &self.condition)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "created_by", &self.created_by)?;
        crate::models::codec::put_some(out, "credits", &self.credits)?;
        out.put("effect", &self.effect)?;
        out.put("feature", &self.feature)?;
        out.put("id", &self.id)?;
        out.put("level", &self.level)?;
        out.put("owner", &self.owner)?;
        crate::models::codec::put_some(out, "policy", &self.policy)?;
        crate::models::codec::put_some(out, "reach", &self.reach)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "resource_type", &self.resource_type)?;
        crate::models::codec::put_some(out, "revoked_at", &self.revoked_at)?;
        crate::models::codec::put_some(out, "revoked_by", &self.revoked_by)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::put_some(out, "valid_from", &self.valid_from)?;
        crate::models::codec::put_some(out, "valid_until", &self.valid_until)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Entitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Entitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
