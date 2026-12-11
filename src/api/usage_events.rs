// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`UsageEvents::list_for_customer`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageEventsListForCustomerOptions {
    /// The metric, by code (or id).
    pub metric: String,
    /// The start, inclusive: a date or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive; at most 93 days after `from`.
    pub to: String,
    /// How many events, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl UsageEventsListForCustomerOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(metric: impl Into<String>, from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            metric: metric.into(),
            from: from.into(),
            to: to.into(),
            limit: None,
            after: None,
        }
    }

    /// Sets the `limit` query parameter.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<i32>) -> Self {
        self.limit = Some(limit.into());
        self
    }

    /// Sets the `limit` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_limit(mut self, limit: Option<i32>) -> Self {
        self.limit = limit;
        self
    }

    /// Sets the `after` query parameter.
    #[must_use]
    pub fn after(mut self, after: impl Into<String>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// Sets the `after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_after(mut self, after: Option<String>) -> Self {
        self.after = after;
        self
    }
}

/// Query and header parameters of [`UsageEvents::list_for_subscription`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct UsageEventsListForSubscriptionOptions {
    /// The metric, by code (or id).
    pub metric: String,
    /// The start, inclusive: a date or an RFC 3339 date-time.
    pub from: String,
    /// The end, exclusive; at most 93 days after `from`.
    pub to: String,
    /// How many events, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl UsageEventsListForSubscriptionOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(metric: impl Into<String>, from: impl Into<String>, to: impl Into<String>) -> Self {
        Self {
            metric: metric.into(),
            from: from.into(),
            to: to.into(),
            limit: None,
            after: None,
        }
    }

    /// Sets the `limit` query parameter.
    #[must_use]
    pub fn limit(mut self, limit: impl Into<i32>) -> Self {
        self.limit = Some(limit.into());
        self
    }

    /// Sets the `limit` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_limit(mut self, limit: Option<i32>) -> Self {
        self.limit = limit;
        self
    }

    /// Sets the `after` query parameter.
    #[must_use]
    pub fn after(mut self, after: impl Into<String>) -> Self {
        self.after = Some(after.into());
        self
    }

    /// Sets the `after` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_after(mut self, after: Option<String>) -> Self {
        self.after = after;
        self
    }
}

/// The usage events API, from
/// [`Usage::events`](crate::api::Usage::events).
#[derive(Clone)]
pub struct UsageEvents {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for UsageEvents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UsageEvents")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl UsageEvents {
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

    fn list_for_customer_request(
        &self,
        id_or_external_id: &str,
        options: UsageEventsListForCustomerOptions,
    ) -> crate::api::Call<crate::models::UsageEventList> {
        let UsageEventsListForCustomerOptions {
            metric,
            from,
            to,
            limit,
            after,
        } = options;

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/usage/events",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_query_param("metric", &metric)
        .with_query_param("from", &from)
        .with_query_param("to", &to)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's usage events
    ///
    /// Plan feature.
    ///
    /// One metric's events, oldest first, paged by cursor, each with the units it adds and its cost
    /// at the price in force. At most 93 days.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/usage/events`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`UsageEvent`](crate::models::UsageEvent) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_for_customer(
        &self,
        id_or_external_id: &str,
        options: UsageEventsListForCustomerOptions,
    ) -> crate::api::PageCall<crate::models::UsageEventList, crate::models::UsageEvent> {
        static WALK: crate::api::pagination::Walk<UsageEventsListForCustomerOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call = move |options: UsageEventsListForCustomerOptions| {
            this.list_for_customer_request(&id_or_external_id, options)
        };
        crate::api::PageCall::new(
            options,
            WALK,
            crate::api::pages::USAGE_EVENTS_LIST_FOR_CUSTOMER,
            call,
        )
    }

    fn list_for_subscription_request(
        &self,
        id_or_external_id: &str,
        options: UsageEventsListForSubscriptionOptions,
    ) -> crate::api::Call<crate::models::UsageEventList> {
        let UsageEventsListForSubscriptionOptions {
            metric,
            from,
            to,
            limit,
            after,
        } = options;

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/usage/events",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_query_param("metric", &metric)
        .with_query_param("from", &from)
        .with_query_param("to", &to)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a subscription's usage events
    ///
    /// Plan feature.
    ///
    /// The events of one metric the subscription bills, oldest first, paged by cursor: with a usage
    /// filter, the customer's events matching it; without, those no other subscription's filter
    /// claims. At most 93 days.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/usage/events`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`UsageEvent`](crate::models::UsageEvent) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_for_subscription(
        &self,
        id_or_external_id: &str,
        options: UsageEventsListForSubscriptionOptions,
    ) -> crate::api::PageCall<crate::models::UsageEventList, crate::models::UsageEvent> {
        static WALK: crate::api::pagination::Walk<UsageEventsListForSubscriptionOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call = move |options: UsageEventsListForSubscriptionOptions| {
            this.list_for_subscription_request(&id_or_external_id, options)
        };
        crate::api::PageCall::new(
            options,
            WALK,
            crate::api::pages::USAGE_EVENTS_LIST_FOR_SUBSCRIPTION,
            call,
        )
    }
}
