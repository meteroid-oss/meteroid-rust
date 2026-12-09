// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// The tenant api API, from the client's
/// [`tenant_api`](crate::api::Meteroid::tenant_api).
#[derive(Clone)]
pub struct TenantApi {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for TenantApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TenantApi")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl TenantApi {
    pub(super) fn new(cfg: std::sync::Arc<Configuration>) -> Self {
        Self {
            cfg,
            options: crate::api::RequestOptions::default(),
        }
    }

    /// Applies `options` (headers, timeout, retries, idempotency key) to the calls made
    /// through the returned value.
    #[must_use]
    pub fn with_options(mut self, options: crate::api::RequestOptions) -> Self {
        self.options = options;
        self
    }

    /// Get the tenant
    ///
    /// The tenant the credentials act on: its environment, reporting currency and the currencies it
    /// bills in.
    ///
    /// `GET /api/v2/tenant`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 429, 500, 503).
    pub fn retrieve(&self) -> crate::api::Call<crate::models::Tenant> {
        crate::request::Request::new(http::Method::GET, "/api/v2/tenant")
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update the tenant
    ///
    /// A JSON merge patch: `available_currencies`, replaced whole. A customer in a new currency can
    /// be created as soon as it is added.
    ///
    /// `PATCH /api/v2/tenant`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn update(
        &self,
        update_tenant: crate::models::UpdateTenant,
    ) -> crate::api::Call<crate::models::Tenant> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/tenant")
            .with_body_param(update_tenant)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
