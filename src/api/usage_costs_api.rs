// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`UsageCostsApi::list_for_customer`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageCostsApiListForCustomerOptions {
    /// The metric, by code (or id).
    pub metric: String,
    /// How long each bucket is.
    pub granularity: Granularity,
    /// The start, inclusive: a date or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive; at most 93 days after `from`.
    pub to: String,
    /// An event property to split the usage by.
    pub group_by: Option<String>,
}

impl UsageCostsApiListForCustomerOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(
        metric: impl Into<String>,
        granularity: impl Into<Granularity>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Self {
        Self {
            metric: metric.into(),
            granularity: granularity.into(),
            from: from.into(),
            to: to.into(),
            group_by: None,
        }
    }

    /// Sets the `group_by` query parameter.
    #[must_use]
    pub fn group_by(mut self, group_by: impl Into<String>) -> Self {
        self.group_by = Some(group_by.into());
        self
    }

    /// Sets the `group_by` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_group_by(mut self, group_by: Option<String>) -> Self {
        self.group_by = group_by;
        self
    }
}

/// Query and header parameters of [`UsageCostsApi::list_for_subscription`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageCostsApiListForSubscriptionOptions {
    /// The metric, by code (or id).
    pub metric: String,
    /// How long each bucket is.
    pub granularity: Granularity,
    /// The start, inclusive: a date or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive; at most 93 days after `from`.
    pub to: String,
    /// An event property to split the usage by.
    pub group_by: Option<String>,
}

impl UsageCostsApiListForSubscriptionOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(
        metric: impl Into<String>,
        granularity: impl Into<Granularity>,
        from: impl Into<String>,
        to: impl Into<String>,
    ) -> Self {
        Self {
            metric: metric.into(),
            granularity: granularity.into(),
            from: from.into(),
            to: to.into(),
            group_by: None,
        }
    }

    /// Sets the `group_by` query parameter.
    #[must_use]
    pub fn group_by(mut self, group_by: impl Into<String>) -> Self {
        self.group_by = Some(group_by.into());
        self
    }

    /// Sets the `group_by` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_group_by(mut self, group_by: Option<String>) -> Self {
        self.group_by = group_by;
        self
    }
}

/// The usage costs API, from
/// [`Usage::costs`](crate::api::Usage::costs).
#[derive(Clone)]
pub struct UsageCostsApi {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for UsageCostsApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsageCostsApi")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl UsageCostsApi {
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

    /// Get a customer's usage costs
    ///
    /// Plan feature.
    ///
    /// One metric's usage and cost per hour, day or month, split by an event property when asked,
    /// summed across the subscriptions billing it. Per-unit prices and rates by dimension cost
    /// exactly; a price depending on the whole period's usage gives what each bucket adds to it
    /// (`exact: false`). At most 93 days.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/usage/costs`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_for_customer(
        &self,
        id_or_external_id: &str,
        options: UsageCostsApiListForCustomerOptions,
    ) -> crate::api::Call<crate::models::UsageCosts> {
        let UsageCostsApiListForCustomerOptions {
            metric,
            granularity,
            from,
            to,
            group_by,
        } = options;

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/usage/costs",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_query_param("metric", &metric)
        .with_query_param("granularity", &granularity)
        .with_query_param("from", &from)
        .with_query_param("to", &to)
        .with_optional_query_param("group_by", group_by)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a subscription's usage costs
    ///
    /// Plan feature.
    ///
    /// As a customer's, counting only the events the subscription bills (for a subscription for a
    /// resource, those attributed to it) and only its own billing periods. At most 93 days.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/usage/costs`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_for_subscription(
        &self,
        id_or_external_id: &str,
        options: UsageCostsApiListForSubscriptionOptions,
    ) -> crate::api::Call<crate::models::UsageCosts> {
        let UsageCostsApiListForSubscriptionOptions {
            metric,
            granularity,
            from,
            to,
            group_by,
        } = options;

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/usage/costs",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_query_param("metric", &metric)
        .with_query_param("granularity", &granularity)
        .with_query_param("from", &from)
        .with_query_param("to", &to)
        .with_optional_query_param("group_by", group_by)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
