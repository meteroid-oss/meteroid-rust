// this file is @generated
use super::{
    connected_account_id::ConnectedAccountId, connection_status::ConnectionStatus,
    connection_type::ConnectionType, customer_ref::CustomerRef, invitation::Invitation,
    onboarding_link::OnboardingLink, onboarding_mode::OnboardingMode,
    organization_id::OrganizationId, tenant_id::TenantId,
};

/// The account created, pending, with the link its owner onboards with.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreatedConnectedAccount {
    /// The organization the account is, once onboarded.
    pub connected_organization: Option<OrganizationId>,

    /// An express account's tenant. A standard account's tenant is named per request
    /// (`x-meteroid-tenant`), its first one by default.
    pub connected_tenant: Option<TenantId>,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: ConnectedAccountId,

    /// An express account's invitation; none for a standard account.
    pub invitation: Option<Invitation>,

    /// The platform's own JSON object.
    pub metadata: Option<std::collections::HashMap<String, serde_json::Value>>,

    /// Null until the account is onboarded.
    pub onboarding_completed_at: Option<chrono::DateTime<chrono::Utc>>,

    /// `express`: the platform's API key acts for it, no user signs in; `full`: its owner also
    /// signs in.
    pub onboarding_mode: OnboardingMode,

    /// The customer the platform bills the account as, in the platform's own tenant.
    pub platform_customer: Option<CustomerRef>,

    /// When it was disconnected; none while connected.
    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    /// `pending` until onboarded, `active` while the platform may act for it, `revoked` once
    /// disconnected, `suspended` while access is suspended.
    pub status: ConnectionStatus,

    /// `express`: created and onboarded by the platform; `standard`: an organization that
    /// authorized the platform through OAuth.
    pub r#type: ConnectionType,

    /// The link its owner onboards with, answered this once.
    pub onboarding_link: OnboardingLink,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatedConnectedAccount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ConnectedAccountId>,
        onboarding_mode: impl Into<OnboardingMode>,
        status: impl Into<ConnectionStatus>,
        r#type: impl Into<ConnectionType>,
        onboarding_link: OnboardingLink,
    ) -> Self {
        Self {
            connected_organization: None,
            connected_tenant: None,
            created_at,
            id: id.into(),
            invitation: None,
            metadata: None,
            onboarding_completed_at: None,
            onboarding_mode: onboarding_mode.into(),
            platform_customer: None,
            revoked_at: None,
            status: status.into(),
            r#type: r#type.into(),
            onboarding_link,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreatedConnectedAccount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("connected_organization")?;
        let field_1 = fields.optional("connected_tenant")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.optional("invitation")?;
        let field_5 = fields.optional("metadata")?;
        let field_6 = fields.optional("onboarding_completed_at")?;
        let field_7 = fields.required("onboarding_mode")?;
        let field_8 = fields.optional("platform_customer")?;
        let field_9 = fields.optional("revoked_at")?;
        let field_10 = fields.required("status")?;
        let field_11 = fields.required("type")?;
        let field_12 = fields.required("onboarding_link")?;
        let rest = fields.rest()?;
        Ok(Self {
            connected_organization: field_0,
            connected_tenant: field_1,
            created_at: field_2,
            id: field_3,
            invitation: field_4,
            metadata: field_5,
            onboarding_completed_at: field_6,
            onboarding_mode: field_7,
            platform_customer: field_8,
            revoked_at: field_9,
            status: field_10,
            r#type: field_11,
            onboarding_link: field_12,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatedConnectedAccount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("connected_organization", &self.connected_organization)?;
        out.put("connected_tenant", &self.connected_tenant)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("invitation", &self.invitation)?;
        out.put("metadata", &self.metadata)?;
        out.put("onboarding_completed_at", &self.onboarding_completed_at)?;
        out.put("onboarding_mode", &self.onboarding_mode)?;
        out.put("platform_customer", &self.platform_customer)?;
        out.put("revoked_at", &self.revoked_at)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        out.put("onboarding_link", &self.onboarding_link)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatedConnectedAccount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatedConnectedAccount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
