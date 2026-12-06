// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`WebhooksEvents::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct WebhooksEventsListOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`). Here a cursor expires with its event, after 30
    /// days by default.
    pub after: Option<String>,
    /// Only the events of these types: repeat the parameter for several
    /// (`?type=invoice.paid&type=invoice.voided`).
    pub r#type: Option<Vec<EventType>>,
}

impl WebhooksEventsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limit: None,
            after: None,
            r#type: None,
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

    /// Sets the `type` query parameter.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<Vec<EventType>>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }

    /// Sets the `type` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_type(mut self, r#type: Option<Vec<EventType>>) -> Self {
        self.r#type = r#type;
        self
    }
}

/// The webhooks events API, from
/// [`Webhooks::events`](crate::api::Webhooks::events).
#[derive(Clone)]
pub struct WebhooksEvents {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for WebhooksEvents {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WebhooksEvents")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl WebhooksEvents {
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

    fn list_request(
        &self,
        options: impl Into<Option<WebhooksEventsListOptions>>,
    ) -> crate::api::Call<crate::models::WebhookEventList> {
        let WebhooksEventsListOptions {
            limit,
            after,
            r#type,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/events")
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_exploded_query_param("type", r#type)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List events
    ///
    /// Every payload sent to your v2 endpoints in the last 30 days (`WEBHOOK_RETENTION_DAYS` when
    /// self-hosted), newest first, exactly as sent: to catch up after an outage. Events no endpoint
    /// subscribed to, v1-only events and test events are not kept. Needs an unrestricted key.
    ///
    /// `GET /api/v2/webhooks/events`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`WebhookEvent`](crate::models::WebhookEvent) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<WebhooksEventsListOptions>>,
    ) -> crate::api::PageCall<crate::models::WebhookEventList, crate::models::WebhookEvent> {
        static WALK: crate::api::pagination::Walk<WebhooksEventsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: WebhooksEventsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::WEBHOOKS_EVENTS_LIST,
            call,
        )
    }

    /// Get an event
    ///
    /// Its payload exactly as its endpoints at a v2 version received it, while it is kept. Needs an
    /// unrestricted key.
    ///
    /// `GET /api/v2/webhooks/events/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::WebhookEvent> {
        crate::request::Request::new(http::Method::GET, "/api/v2/webhooks/events/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
