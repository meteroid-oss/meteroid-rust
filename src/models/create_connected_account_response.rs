// this file is @generated
use super::{
    connected_account_id::ConnectedAccountId, connection_status::ConnectionStatus,
    connection_type::ConnectionType, country_code::CountryCode, customer_id::CustomerId,
    onboarding_link_response::OnboardingLinkResponse, onboarding_mode::OnboardingMode,
    organization_id::OrganizationId, tenant_id::TenantId,
};

/// The created account (same fields as `ConnectedAccount`) plus its onboarding link.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreateConnectedAccountResponse {
    /// For express accounts in pending status, this may be None until onboarding completes
    pub connected_organization_id: Option<OrganizationId>,

    /// Tenant ID for express accounts (single-tenant). None for standard accounts (use tenant header).
    pub connected_tenant_id: Option<TenantId>,

    pub connection_type: ConnectionType,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: ConnectedAccountId,

    pub metadata: Option<serde_json::Value>,

    pub onboarding_completed_at: Option<chrono::DateTime<chrono::Utc>>,

    pub onboarding_mode: OnboardingMode,

    /// Country code for the organization to be created (express flow only)
    pub pending_country: Option<CountryCode>,

    /// Email of the user being invited (express flow only)
    pub pending_email: Option<String>,

    /// Name of the organization to be created (express flow only)
    pub pending_organization_name: Option<String>,

    pub platform_customer_id: Option<CustomerId>,

    pub platform_organization_id: OrganizationId,

    pub revoked_at: Option<chrono::DateTime<chrono::Utc>>,

    pub status: ConnectionStatus,

    pub onboarding_link: OnboardingLinkResponse,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateConnectedAccountResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        connection_type: impl Into<ConnectionType>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ConnectedAccountId>,
        onboarding_mode: impl Into<OnboardingMode>,
        platform_organization_id: impl Into<OrganizationId>,
        status: impl Into<ConnectionStatus>,
        onboarding_link: OnboardingLinkResponse,
    ) -> Self {
        Self {
            connected_organization_id: None,
            connected_tenant_id: None,
            connection_type: connection_type.into(),
            created_at,
            id: id.into(),
            metadata: None,
            onboarding_completed_at: None,
            onboarding_mode: onboarding_mode.into(),
            pending_country: None,
            pending_email: None,
            pending_organization_name: None,
            platform_customer_id: None,
            platform_organization_id: platform_organization_id.into(),
            revoked_at: None,
            status: status.into(),
            onboarding_link,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreateConnectedAccountResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("connected_organization_id")?;
        let field_1 = fields.optional("connected_tenant_id")?;
        let field_2 = fields.required("connection_type")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.optional("metadata")?;
        let field_6 = fields.optional("onboarding_completed_at")?;
        let field_7 = fields.required("onboarding_mode")?;
        let field_8 = fields.optional("pending_country")?;
        let field_9 = fields.optional("pending_email")?;
        let field_10 = fields.optional("pending_organization_name")?;
        let field_11 = fields.optional("platform_customer_id")?;
        let field_12 = fields.required("platform_organization_id")?;
        let field_13 = fields.optional("revoked_at")?;
        let field_14 = fields.required("status")?;
        let field_15 = fields.required("onboarding_link")?;
        let rest = fields.rest()?;
        Ok(Self {
            connected_organization_id: field_0,
            connected_tenant_id: field_1,
            connection_type: field_2,
            created_at: field_3,
            id: field_4,
            metadata: field_5,
            onboarding_completed_at: field_6,
            onboarding_mode: field_7,
            pending_country: field_8,
            pending_email: field_9,
            pending_organization_name: field_10,
            platform_customer_id: field_11,
            platform_organization_id: field_12,
            revoked_at: field_13,
            status: field_14,
            onboarding_link: field_15,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateConnectedAccountResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("connected_organization_id", &self.connected_organization_id)?;
        out.put("connected_tenant_id", &self.connected_tenant_id)?;
        out.put("connection_type", &self.connection_type)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(
            out,
            "onboarding_completed_at",
            &self.onboarding_completed_at,
        )?;
        out.put("onboarding_mode", &self.onboarding_mode)?;
        crate::models::codec::put_some(out, "pending_country", &self.pending_country)?;
        crate::models::codec::put_some(out, "pending_email", &self.pending_email)?;
        crate::models::codec::put_some(
            out,
            "pending_organization_name",
            &self.pending_organization_name,
        )?;
        out.put("platform_customer_id", &self.platform_customer_id)?;
        out.put("platform_organization_id", &self.platform_organization_id)?;
        crate::models::codec::put_some(out, "revoked_at", &self.revoked_at)?;
        out.put("status", &self.status)?;
        out.put("onboarding_link", &self.onboarding_link)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateConnectedAccountResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateConnectedAccountResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
