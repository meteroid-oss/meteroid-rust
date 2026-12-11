// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Usage::retrieve_for_customer`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageRetrieveForCustomerOptions {
    /// The start, inclusive: a date (midnight UTC) or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive: a date or an RFC 3339 date-time, at most 366 days after `from`.
    pub to: String,
    /// Only this metric, by code (or id).
    pub metric: Option<String>,
}

impl UsageRetrieveForCustomerOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            metric: None,
        }
    }

    /// Sets the `metric` query parameter.
    #[must_use]
    pub fn metric(mut self, metric: impl Into<String>) -> Self {
        self.metric = Some(metric.into());
        self
    }

    /// Sets the `metric` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_metric(mut self, metric: Option<String>) -> Self {
        self.metric = metric;
        self
    }
}

/// Query and header parameters of [`Usage::retrieve_unattributed`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct UsageRetrieveUnattributedOptions {
    /// The start, inclusive; the first day of the current month (UTC) when left out.
    pub from: Option<String>,
    /// The end, exclusive, at most 366 days after `from`; the first day of the next month when
    /// left out.
    pub to: Option<String>,
}

impl UsageRetrieveUnattributedOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            from: None,
            to: None,
        }
    }

    /// Sets the `from` query parameter.
    #[must_use]
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Sets the `from` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_from(mut self, from: Option<String>) -> Self {
        self.from = from;
        self
    }

    /// Sets the `to` query parameter.
    #[must_use]
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// Sets the `to` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_to(mut self, to: Option<String>) -> Self {
        self.to = to;
        self
    }
}

/// Query and header parameters of [`Usage::retrieve_for_subscription`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct UsageRetrieveForSubscriptionOptions {
    /// The start, inclusive: a date or an RFC 3339 date-time; the current period's start when
    /// left out.
    pub from: Option<String>,
    /// The end, exclusive, at most 366 days after `from`; the current period's end when left
    /// out.
    pub to: Option<String>,
    /// Only this metric, by code (or id).
    pub metric: Option<String>,
}

impl UsageRetrieveForSubscriptionOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            from: None,
            to: None,
            metric: None,
        }
    }

    /// Sets the `from` query parameter.
    #[must_use]
    pub fn from(mut self, from: impl Into<String>) -> Self {
        self.from = Some(from.into());
        self
    }

    /// Sets the `from` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_from(mut self, from: Option<String>) -> Self {
        self.from = from;
        self
    }

    /// Sets the `to` query parameter.
    #[must_use]
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to = Some(to.into());
        self
    }

    /// Sets the `to` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_to(mut self, to: Option<String>) -> Self {
        self.to = to;
        self
    }

    /// Sets the `metric` query parameter.
    #[must_use]
    pub fn metric(mut self, metric: impl Into<String>) -> Self {
        self.metric = Some(metric.into());
        self
    }

    /// Sets the `metric` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_metric(mut self, metric: Option<String>) -> Self {
        self.metric = metric;
        self
    }
}

/// Query and header parameters of [`Usage::retrieve_summary`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageRetrieveSummaryOptions {
    /// The start, inclusive: a date (midnight UTC) or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive: a date or an RFC 3339 date-time, at most 366 days after `from`.
    pub to: String,
    /// Only this metric, by code (or id).
    pub metric: Option<String>,
}

impl UsageRetrieveSummaryOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            metric: None,
        }
    }

    /// Sets the `metric` query parameter.
    #[must_use]
    pub fn metric(mut self, metric: impl Into<String>) -> Self {
        self.metric = Some(metric.into());
        self
    }

    /// Sets the `metric` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_metric(mut self, metric: Option<String>) -> Self {
        self.metric = metric;
        self
    }
}

/// The usage API, from the client's
/// [`usage`](crate::api::Meteroid::usage).
#[derive(Clone)]
pub struct Usage {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Usage")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Usage {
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

    /// The costs API, with the options of this one.
    #[must_use]
    pub fn costs(&self) -> super::UsageCostsApi {
        super::UsageCostsApi::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The events API, with the options of this one.
    #[must_use]
    pub fn events(&self) -> super::UsageEvents {
        super::UsageEvents::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// Get a customer's usage
    ///
    /// Its usage of each live metric (or of `metric`) over `[from, to)`, across its subscriptions,
    /// split by the metric's dimensions; 366 days at most. Counts towards the usage reads' rate limit.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/usage`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve_for_customer(
        &self,
        id_or_external_id: &str,
        options: UsageRetrieveForCustomerOptions,
    ) -> crate::api::Call<crate::models::UsageReport> {
        let UsageRetrieveForCustomerOptions { from, to, metric } = options;

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/usage",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_query_param("from", &from)
        .with_query_param("to", &to)
        .with_optional_query_param("metric", metric)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a customer's unattributed usage
    ///
    /// Its usage no subscription bills: while only subscriptions for resources price a metric (none
    /// for the customer itself), the events attributed to none of their resources.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/usage/unattributed`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve_unattributed(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<UsageRetrieveUnattributedOptions>>,
    ) -> crate::api::Call<crate::models::UnattributedUsage> {
        let UsageRetrieveUnattributedOptions { from, to } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/usage/unattributed",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("from", from)
        .with_optional_query_param("to", to)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a subscription's usage
    ///
    /// Usage of each metric it bills over `[from, to)`, the current period by default. For the
    /// current period it also carries, in beta, the costs so far and where the period is heading
    /// (`projected_quantity`, `projected_costs`, `projected_totals`). That reading, quantities
    /// included, is shared for up to 30 seconds (`computed_at`); sending events drops it, but
    /// metering takes a few seconds to count them. To poll for events just sent, pass `from` and
    /// `to`: a range is read afresh each time. Counts towards the usage reads' rate limit.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/usage`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve_for_subscription(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<UsageRetrieveForSubscriptionOptions>>,
    ) -> crate::api::Call<crate::models::UsageReport> {
        let UsageRetrieveForSubscriptionOptions { from, to, metric } =
            options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/usage",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("from", from)
        .with_optional_query_param("to", to)
        .with_optional_query_param("metric", metric)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Estimate an event's fee
    ///
    /// Plan feature.
    ///
    /// What the event would add to the subscription's next invoice if ingested now, given this
    /// period's usage; nothing is written. With tiers, volumes or packages, it is what the period's
    /// price gains with the event. Before discounts, credits and tax. Counts towards the usage reads'
    /// rate limit.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/usage/estimate`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn estimate(
        &self,
        id_or_external_id: &str,
        estimate_usage: crate::models::EstimateUsage,
    ) -> crate::api::Call<crate::models::UsageEstimate> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/usage/estimate",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(estimate_usage)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get the usage summary
    ///
    /// The tenant's usage of each live metric (or of `metric`) over `[from, to)`, all customers
    /// together; 366 days at most. Counts towards the usage reads' rate limit.
    ///
    /// `GET /api/v2/usage/summary`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn retrieve_summary(
        &self,
        options: UsageRetrieveSummaryOptions,
    ) -> crate::api::Call<crate::models::UsageReport> {
        let UsageRetrieveSummaryOptions { from, to, metric } = options;

        crate::request::Request::new(http::Method::GET, "/api/v2/usage/summary")
            .with_query_param("from", &from)
            .with_query_param("to", &to)
            .with_optional_query_param("metric", metric)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
