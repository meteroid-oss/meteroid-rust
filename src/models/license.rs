// this file is @generated
use super::{
    customer_id::CustomerId, license_id::LicenseId, license_status::LicenseStatus,
    subscription_id::SubscriptionId,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct License {
    /// Issued automatically for a subscription to a plan that issues licenses.
    pub auto_issued: bool,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub customer_id: CustomerId,

    pub customer_name: String,

    /// Ephemeral: each activation of the reusable code gets a license of this many hours.
    pub ephemeral_hours: Option<i32>,

    /// Whether the activation code can still be retrieved: only until activation or revocation.
    pub has_activation_code: bool,

    pub id: LicenseId,

    /// The installation the license is bound to, once activated.
    pub instance_id: Option<String>,

    pub last_refreshed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Signed into the license as is.
    pub metadata: std::collections::HashMap<String, String>,

    /// Issued as a signed offline license: never activated nor refreshed.
    pub offline: bool,

    pub plan_name: Option<String>,

    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Revoked to stop at once: the installation drops its license on its next refresh instead
    /// of keeping it until it expires.
    pub revoked_immediately: bool,

    pub status: LicenseStatus,

    pub subscription_id: Option<SubscriptionId>,

    /// Lifetime of each license token the installation receives on refresh; for an offline
    /// license, the lifetime it was issued with.
    pub validity_days: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl License {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        auto_issued: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        customer_id: impl Into<CustomerId>,
        customer_name: impl Into<String>,
        has_activation_code: bool,
        id: impl Into<LicenseId>,
        metadata: std::collections::HashMap<String, String>,
        offline: bool,
        revoked_immediately: bool,
        status: impl Into<LicenseStatus>,
        validity_days: i32,
    ) -> Self {
        Self {
            auto_issued,
            created_at,
            customer_id: customer_id.into(),
            customer_name: customer_name.into(),
            ephemeral_hours: None,
            has_activation_code,
            id: id.into(),
            instance_id: None,
            last_refreshed_at: None,
            metadata,
            offline,
            plan_name: None,
            revoked_at: None,
            revoked_immediately,
            status: status.into(),
            subscription_id: None,
            validity_days,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for License {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_issued")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("customer_id")?;
        let field_3 = fields.required("customer_name")?;
        let field_4 = fields.optional("ephemeral_hours")?;
        let field_5 = fields.required("has_activation_code")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.optional("instance_id")?;
        let field_8 = fields.optional("last_refreshed_at")?;
        let field_9 = fields.required("metadata")?;
        let field_10 = fields.required("offline")?;
        let field_11 = fields.optional("plan_name")?;
        let field_12 = fields.optional("revoked_at")?;
        let field_13 = fields.required("revoked_immediately")?;
        let field_14 = fields.required("status")?;
        let field_15 = fields.optional("subscription_id")?;
        let field_16 = fields.required("validity_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_issued: field_0,
            created_at: field_1,
            customer_id: field_2,
            customer_name: field_3,
            ephemeral_hours: field_4,
            has_activation_code: field_5,
            id: field_6,
            instance_id: field_7,
            last_refreshed_at: field_8,
            metadata: field_9,
            offline: field_10,
            plan_name: field_11,
            revoked_at: field_12,
            revoked_immediately: field_13,
            status: field_14,
            subscription_id: field_15,
            validity_days: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for License {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_issued", &self.auto_issued)?;
        out.put("created_at", &self.created_at)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("customer_name", &self.customer_name)?;
        crate::models::codec::put_some(out, "ephemeral_hours", &self.ephemeral_hours)?;
        out.put("has_activation_code", &self.has_activation_code)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "instance_id", &self.instance_id)?;
        crate::models::codec::put_some(out, "last_refreshed_at", &self.last_refreshed_at)?;
        out.put("metadata", &self.metadata)?;
        out.put("offline", &self.offline)?;
        crate::models::codec::put_some(out, "plan_name", &self.plan_name)?;
        crate::models::codec::put_some(out, "revoked_at", &self.revoked_at)?;
        out.put("revoked_immediately", &self.revoked_immediately)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("validity_days", &self.validity_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for License {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for License {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
