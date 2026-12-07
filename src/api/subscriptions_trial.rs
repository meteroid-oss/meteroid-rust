// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsTrial::end`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsTrialEndOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsTrialEndOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`SubscriptionsTrial::extend`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsTrialExtendOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsTrialExtendOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            idempotency_key: None,
        }
    }

    /// Sets the `Idempotency-Key` header parameter.
    #[must_use]
    pub fn idempotency_key(mut self, idempotency_key: impl Into<String>) -> Self {
        self.idempotency_key = Some(idempotency_key.into());
        self
    }

    /// Sets the `Idempotency-Key` header parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_idempotency_key(mut self, idempotency_key: Option<String>) -> Self {
        self.idempotency_key = idempotency_key;
        self
    }
}

/// The subscriptions trial API, from
/// [`Subscriptions::trial`](crate::api::Subscriptions::trial).
#[derive(Clone)]
pub struct SubscriptionsTrial {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsTrial {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsTrial")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsTrial {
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

    /// End a subscription's trial now
    ///
    /// The trial ends today and its end action applies now: a converting trial starts billing today,
    /// its opening invoice issued; one cancelling at its end ends the subscription today; one
    /// switching plan switches today; one awaiting a decision converts. An `Idempotency-Key` is
    /// required.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/trial/end`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn end(
        &self,
        id_or_external_id: &str,
        options: SubscriptionsTrialEndOptions,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsTrialEndOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/trial/end",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Preview ending a subscription's trial now
    ///
    /// What `POST …/trial/end` would do today, nothing written: how the trial ends, the invoice it
    /// issues (the opening invoice of a conversion, priced as the checkout prices it), and the
    /// subscription it leaves.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/trial/end/preview`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn preview_end(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::TrialEndPreview> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/trial/end/preview",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Extend a subscription's trial
    ///
    /// Its end moves later, to `end_date` or by `days`, and what follows it with it: a trial cancelling
    /// at its end cancels on the new one, a trial switching plan switches then, billing starts on the
    /// new end. A trial awaiting a decision is extended from today. Refused while other changes are
    /// scheduled from its current end.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/trial/extend`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn extend(
        &self,
        id_or_external_id: &str,
        extend_trial: crate::models::ExtendTrial,
        options: impl Into<Option<SubscriptionsTrialExtendOptions>>,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsTrialExtendOptions { idempotency_key } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/trial/extend",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_body_param(extend_trial)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
