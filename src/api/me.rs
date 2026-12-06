// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// The me API, from the client's
/// [`me`](crate::api::Meteroid::me).
#[derive(Clone)]
pub struct Me {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Me {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Me")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Me {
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

    /// Get the calling credentials
    ///
    /// What the key of the request is: its tenant (environment and currency), its organization and
    /// the key itself (never its secret), and the instance serving it (edition and license). A first
    /// call to check a key works; a restricted key reads it too.
    ///
    /// `GET /api/v2/me`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 429, 500, 503).
    pub fn retrieve(&self) -> crate::api::Call<crate::models::Caller> {
        crate::request::Request::new(http::Method::GET, "/api/v2/me")
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
