// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Events::ingest`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EventsIngestOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl EventsIngestOptions {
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

/// Query and header parameters of [`Events::ingest_segment`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EventsIngestSegmentOptions {
    /// Which identity is the customer's alias: `group` (the default) or `user`.
    pub customer: Option<IngestSegmentEventsCustomer>,
    /// Accept timestamps up to 13 months ago instead of 24 hours.
    pub allow_backfilling: Option<bool>,
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl EventsIngestSegmentOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            allow_backfilling: None,
            idempotency_key: None,
        }
    }

    /// Sets the `customer` query parameter.
    #[must_use]
    pub fn customer(mut self, customer: impl Into<IngestSegmentEventsCustomer>) -> Self {
        self.customer = Some(customer.into());
        self
    }

    /// Sets the `customer` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_customer(mut self, customer: Option<IngestSegmentEventsCustomer>) -> Self {
        self.customer = customer;
        self
    }

    /// Sets the `allow_backfilling` query parameter.
    #[must_use]
    pub fn allow_backfilling(mut self, allow_backfilling: impl Into<bool>) -> Self {
        self.allow_backfilling = Some(allow_backfilling.into());
        self
    }

    /// Sets the `allow_backfilling` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_allow_backfilling(mut self, allow_backfilling: Option<bool>) -> Self {
        self.allow_backfilling = allow_backfilling;
        self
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

/// Query and header parameters of [`Events::amend`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EventsAmendOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl EventsAmendOptions {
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

/// Query and header parameters of [`Events::void`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EventsVoidOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl EventsVoidOptions {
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

/// The events API, from the client's
/// [`events`](crate::api::Meteroid::events).
#[derive(Clone)]
pub struct Events {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Events {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Events")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Events {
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

    /// Ingest events
    ///
    /// 1 to 500 events a request, the body 1 MB at most. Properties are stored as text (`1048576`,
    /// `true`).
    ///
    /// Events are deduplicated by `event_id` and `customer` for 35 days: the first copy is kept,
    /// later ones are ignored even if they differ. An event dated in an invoiced period is stored
    /// but never billed.
    ///
    /// One rejected event refuses the whole batch (`422 validation_failed`, each at its pointer in
    /// `errors`, like `/events/3/customer`); resending the fixed batch is safe. With
    /// `allow_partial_failures`, the others are ingested and `rejected` lists the refused ones.
    ///
    /// `POST /api/v2/events/ingest`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 413, 422, 429, 500, 503).
    pub fn ingest(
        &self,
        ingest_events: crate::models::IngestEvents,
        options: impl Into<Option<EventsIngestOptions>>,
    ) -> crate::api::Call<crate::models::IngestEventsResult> {
        let EventsIngestOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/ingest")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(ingest_events)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Ingest Segment events
    ///
    /// Plan feature.
    ///
    /// For Segment's Webhooks (Actions) destination: one `track` event or up to 4,000, the body
    /// 1 MB at most. `messageId` is the `event_id`, `event` the code, and the customer the alias in
    /// `context.groupId` (or `groupId`), or in `userId` with `customer=user`. Timestamps follow
    /// `/events/ingest`.
    ///
    /// `rejected` lists refused events at their pointer (`/3/userId`). A `429` ingests nothing;
    /// after a `503`, `detail` names the first event not ingested. Resending is safe: events are
    /// deduplicated by `messageId` and customer for 35 days. Pick `customer` once per source, or
    /// the same events are billed again to other customers.
    ///
    /// `POST /api/v2/events/segment`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 413, 422, 429, 500, 503).
    pub fn ingest_segment(
        &self,
        segment_track_event: Vec<crate::models::SegmentTrackEvent>,
        options: impl Into<Option<EventsIngestSegmentOptions>>,
    ) -> crate::api::Call<crate::models::IngestEventsResult> {
        let EventsIngestSegmentOptions {
            customer,
            allow_backfilling,
            idempotency_key,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/segment")
            .with_optional_query_param("customer", customer)
            .with_optional_query_param("allow_backfilling", allow_backfilling)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(segment_track_event)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Amend an event
    ///
    /// Plan feature.
    ///
    /// Replaces an ingested event's timestamp and properties, asynchronously. To change its code or
    /// customer, void it and send a new one. Only for events ingested in the last 35 days, neither
    /// timestamp in an invoiced period; tenants keeping the last copy of events resend instead. A
    /// just-ingested event can answer `404`: wait for one change to show before the next (the
    /// latest `ingested_at` wins).
    ///
    /// `POST /api/v2/events/{id}/amend`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn amend(
        &self,
        id: &str,
        amend_event: crate::models::AmendEvent,
        options: impl Into<Option<EventsAmendOptions>>,
    ) -> crate::api::Call<crate::models::EventChange> {
        let EventsAmendOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/{id}/amend")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(amend_event)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Void an event
    ///
    /// Plan feature.
    ///
    /// Voids an ingested event, asynchronously. Only for events ingested in the last 35 days,
    /// outside an invoiced period; tenants keeping the last copy of events resend instead. A
    /// just-ingested event, or a retried void already applied, can answer `404`: wait for one
    /// change to show before the next.
    ///
    /// `POST /api/v2/events/{id}/void`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn void(
        &self,
        id: &str,
        void_event: crate::models::VoidEvent,
        options: impl Into<Option<EventsVoidOptions>>,
    ) -> crate::api::Call<crate::models::EventChange> {
        let EventsVoidOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/events/{id}/void")
            .with_path_param("id", id)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(void_event)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
