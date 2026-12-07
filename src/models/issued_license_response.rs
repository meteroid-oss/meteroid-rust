// this file is @generated
use super::{
    customer_ref::CustomerRef, license_delivery::LicenseDelivery, license_id::LicenseId,
    license_status::LicenseStatus, subscription_ref::SubscriptionRef,
};

/// The license issued, with what delivers it: its activation code (online, ephemeral) or the
/// signed license (offline).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct IssuedLicenseResponse {
    /// Issued automatically for a subscription to a plan that issues licenses.
    pub auto_issued: bool,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub customer: CustomerRef,

    /// How it reaches its installation.
    pub delivery: LicenseDelivery,

    /// Ephemeral: the lifetime of the license each activation gets.
    pub ephemeral_hours: Option<i32>,

    /// Whether the activation code can still be read: until activation or revocation (an
    /// ephemeral license's, until revoked).
    pub has_activation_code: bool,

    pub id: LicenseId,

    /// The installation the license is bound to, once activated or when signed for one.
    pub instance_id: Option<String>,

    /// When the installation last refreshed it; none before.
    pub last_refreshed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Signed into the license as is.
    pub metadata: std::collections::HashMap<String, String>,

    /// Null while not revoked.
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Revoked to stop at once: the installation drops its license on its next refresh instead
    /// of keeping it until it expires.
    pub revoked_immediately: bool,

    pub status: LicenseStatus,

    /// The subscription it is renewed with and carries the plan's entitlements of; none for a
    /// license issued to the customer alone.
    pub subscription: Option<SubscriptionRef>,

    /// Online: the lifetime of each token the installation refreshes. Offline: the lifetime it
    /// was signed with.
    pub validity_days: i32,

    /// Online: the one-time code the customer enters in their installation. Ephemeral: the
    /// reusable code, e.g. a CI secret.
    pub activation_code: Option<String>,

    /// Offline: the signed license (a JWT) to install.
    pub offline_license: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IssuedLicenseResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        auto_issued: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        delivery: impl Into<LicenseDelivery>,
        has_activation_code: bool,
        id: impl Into<LicenseId>,
        metadata: std::collections::HashMap<String, String>,
        revoked_immediately: bool,
        status: impl Into<LicenseStatus>,
        validity_days: i32,
    ) -> Self {
        Self {
            auto_issued,
            created_at,
            customer,
            delivery: delivery.into(),
            ephemeral_hours: None,
            has_activation_code,
            id: id.into(),
            instance_id: None,
            last_refreshed_at: None,
            metadata,
            revoked_at: None,
            revoked_immediately,
            status: status.into(),
            subscription: None,
            validity_days,
            activation_code: None,
            offline_license: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for IssuedLicenseResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_issued")?;
        let field_1 = fields.required("created_at")?;
        let field_2 = fields.required("customer")?;
        let field_3 = fields.required("delivery")?;
        let field_4 = fields.optional("ephemeral_hours")?;
        let field_5 = fields.required("has_activation_code")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.optional("instance_id")?;
        let field_8 = fields.optional("last_refreshed_at")?;
        let field_9 = fields.required("metadata")?;
        let field_10 = fields.optional("revoked_at")?;
        let field_11 = fields.required("revoked_immediately")?;
        let field_12 = fields.required("status")?;
        let field_13 = fields.optional("subscription")?;
        let field_14 = fields.required("validity_days")?;
        let field_15 = fields.optional("activation_code")?;
        let field_16 = fields.optional("offline_license")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_issued: field_0,
            created_at: field_1,
            customer: field_2,
            delivery: field_3,
            ephemeral_hours: field_4,
            has_activation_code: field_5,
            id: field_6,
            instance_id: field_7,
            last_refreshed_at: field_8,
            metadata: field_9,
            revoked_at: field_10,
            revoked_immediately: field_11,
            status: field_12,
            subscription: field_13,
            validity_days: field_14,
            activation_code: field_15,
            offline_license: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IssuedLicenseResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_issued", &self.auto_issued)?;
        out.put("created_at", &self.created_at)?;
        out.put("customer", &self.customer)?;
        out.put("delivery", &self.delivery)?;
        out.put("ephemeral_hours", &self.ephemeral_hours)?;
        out.put("has_activation_code", &self.has_activation_code)?;
        out.put("id", &self.id)?;
        out.put("instance_id", &self.instance_id)?;
        out.put("last_refreshed_at", &self.last_refreshed_at)?;
        out.put("metadata", &self.metadata)?;
        out.put("revoked_at", &self.revoked_at)?;
        out.put("revoked_immediately", &self.revoked_immediately)?;
        out.put("status", &self.status)?;
        out.put("subscription", &self.subscription)?;
        out.put("validity_days", &self.validity_days)?;
        crate::models::codec::put_some(out, "activation_code", &self.activation_code)?;
        crate::models::codec::put_some(out, "offline_license", &self.offline_license)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IssuedLicenseResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IssuedLicenseResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
