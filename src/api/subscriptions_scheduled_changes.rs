// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// The subscriptions scheduled changes API, from
/// [`Subscriptions::scheduled_changes`](crate::api::Subscriptions::scheduled_changes).
#[derive(Clone)]
pub struct SubscriptionsScheduledChanges {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsScheduledChanges {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsScheduledChanges")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsScheduledChanges {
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

    /// List a subscription's scheduled changes
    ///
    /// The changes waiting for their date, soonest first: plan changes, cancellations, amendments and
    /// phases (Enterprise) scheduled for the period's end or a date. `DELETE
    /// …/scheduled-changes/{id}` revokes one.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/scheduled-changes`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::ScheduledChangeList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/scheduled-changes",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Revoke a scheduled change
    ///
    /// Withdraws a change waiting for its date, by its id in `GET …/scheduled-changes` (or the
    /// `scheduled_change` its change answered): a plan change, an amendment or a cancellation (for a
    /// cancellation, the same as `POST …/cancel/revoke`). The subscription stays as it is.
    ///
    /// `DELETE /api/v2/subscriptions/{id_or_external_id}/scheduled-changes/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn revoke(
        &self,
        id_or_external_id: &str,
        id: &str,
    ) -> crate::api::Call<crate::models::Subscription> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/subscriptions/{id_or_external_id}/scheduled-changes/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
