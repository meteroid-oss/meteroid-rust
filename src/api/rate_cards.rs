// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`RateCards::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsListOptions {
    /// Only the cards rating this metric, by code or id.
    pub metric: Option<String>,
    /// Archived cards too.
    pub include_archived: Option<bool>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first.
    pub order: Option<Order>,
}

impl RateCardsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            metric: None,
            include_archived: None,
            limit: None,
            after: None,
            order: None,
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

    /// Sets the `include_archived` query parameter.
    #[must_use]
    pub fn include_archived(mut self, include_archived: impl Into<bool>) -> Self {
        self.include_archived = Some(include_archived.into());
        self
    }

    /// Sets the `include_archived` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_include_archived(mut self, include_archived: Option<bool>) -> Self {
        self.include_archived = include_archived;
        self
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

    /// Sets the `order` query parameter.
    #[must_use]
    pub fn order(mut self, order: impl Into<Order>) -> Self {
        self.order = Some(order.into());
        self
    }

    /// Sets the `order` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_order(mut self, order: Option<Order>) -> Self {
        self.order = order;
        self
    }
}

/// Query and header parameters of [`RateCards::create`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RateCardsCreateOptions {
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

/// Query and header parameters of [`RateCards::retrieve`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsRetrieveOptions {
    /// The day the rates are read on; today when left out.
    pub at: Option<chrono::NaiveDate>,
}

impl RateCardsRetrieveOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self { at: None }
    }

    /// Sets the `at` query parameter.
    #[must_use]
    pub fn at(mut self, at: impl Into<chrono::NaiveDate>) -> Self {
        self.at = Some(at.into());
        self
    }

    /// Sets the `at` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_at(mut self, at: Option<chrono::NaiveDate>) -> Self {
        self.at = at;
        self
    }
}

/// Query and header parameters of [`RateCards::archive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsArchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RateCardsArchiveOptions {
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

/// Query and header parameters of [`RateCards::list_changes`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsListChangesOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl RateCardsListChangesOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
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

/// Query and header parameters of [`RateCards::update_rates`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsUpdateRatesOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RateCardsUpdateRatesOptions {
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

/// Query and header parameters of [`RateCards::unarchive`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct RateCardsUnarchiveOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl RateCardsUnarchiveOptions {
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

/// The rate cards API, from the client's
/// [`rate_cards`](crate::api::Meteroid::rate_cards).
#[derive(Clone)]
pub struct RateCards {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for RateCards {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RateCards")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl RateCards {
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
        options: impl Into<Option<RateCardsListOptions>>,
    ) -> crate::api::Call<crate::models::RateCardList> {
        let RateCardsListOptions {
            metric,
            include_archived,
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/rate-cards")
            .with_optional_query_param("metric", metric)
            .with_optional_query_param("include_archived", include_archived)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_optional_query_param("order", order)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List rate cards
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// The tenant's cards newest first unless `order=asc`, paged by cursor, without their rates (read a
    /// card for them); archived ones only with `include_archived`.
    ///
    /// `GET /api/v2/rate-cards`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`RateCardSummary`](crate::models::RateCardSummary) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 422, 429, 500, 503).
    pub fn list(
        &self,
        options: impl Into<Option<RateCardsListOptions>>,
    ) -> crate::api::PageCall<crate::models::RateCardList, crate::models::RateCardSummary> {
        static WALK: crate::api::pagination::Walk<RateCardsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let this = self.clone();
        let call = move |options: RateCardsListOptions| this.list_request(options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::RATE_CARDS_LIST,
            call,
        )
    }

    /// Create a rate card
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Answers the card created, without rates: set them with `PATCH …/rates`. What it rates (its
    /// metric, dimensions, denomination, credit unit and unit size) never changes. A taken `code` is
    /// refused (`409 code_taken`), as is a metric that does not add up.
    ///
    /// `POST /api/v2/rate-cards`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        create_rate_card: crate::models::CreateRateCard,
        options: impl Into<Option<RateCardsCreateOptions>>,
    ) -> crate::api::Call<crate::models::RateCard> {
        let RateCardsCreateOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::POST, "/api/v2/rate-cards")
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(create_rate_card)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Get a rate card
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// The card with the rate of each key and currency in force on `at` (today by default), and
    /// the changes scheduled after it.
    ///
    /// `GET /api/v2/rate-cards/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_code: &str,
        options: impl Into<Option<RateCardsRetrieveOptions>>,
    ) -> crate::api::Call<crate::models::RateCard> {
        let RateCardsRetrieveOptions { at } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/rate-cards/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_query_param("at", at)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Update a rate card
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// A JSON merge patch of its name and what unmatched usage does. What it rates never changes.
    ///
    /// `PATCH /api/v2/rate-cards/{id_or_code}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_code: &str,
        update_rate_card: crate::models::UpdateRateCard,
    ) -> crate::api::Call<crate::models::RateCard> {
        crate::request::Request::new(http::Method::PATCH, "/api/v2/rate-cards/{id_or_code}")
            .with_path_param("id_or_code", id_or_code)
            .with_body_param(update_rate_card)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Archive a rate card
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Off the catalog for new prices (a plan draft, an add-on or a subscription's own charge
    /// pricing by it is refused); the prices it rates keep rating, and its rates can still be set.
    /// Recorded in its changes.
    ///
    /// `POST /api/v2/rate-cards/{id_or_code}/archive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn archive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<RateCardsArchiveOptions>>,
    ) -> crate::api::Call<crate::models::RateCard> {
        let RateCardsArchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/rate-cards/{id_or_code}/archive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    fn list_changes_request(
        &self,
        id_or_code: &str,
        options: impl Into<Option<RateCardsListChangesOptions>>,
    ) -> crate::api::Call<crate::models::RateCardChangeList> {
        let RateCardsListChangesOptions { limit, after } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/rate-cards/{id_or_code}/changes")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List a rate card's changes
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Newest first: its creation, each batch of rates with the rate each key had before, and each
    /// rename, with who made it. Paged by cursor like every list.
    ///
    /// `GET /api/v2/rate-cards/{id_or_code}/changes`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`RateCardChange`](crate::models::RateCardChange) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_changes(
        &self,
        id_or_code: &str,
        options: impl Into<Option<RateCardsListChangesOptions>>,
    ) -> crate::api::PageCall<crate::models::RateCardChangeList, crate::models::RateCardChange>
    {
        static WALK: crate::api::pagination::Walk<RateCardsListChangesOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_code = id_or_code.to_string();
        let this = self.clone();
        let call = move |options: RateCardsListChangesOptions| {
            this.list_changes_request(&id_or_code, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::RATE_CARDS_LIST_CHANGES,
            call,
        )
    }

    /// Set a rate card's rates
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Sets or removes the rates of the keys and currencies listed, from `effective_from` (today by
    /// default); others are untouched. The body lists changes, not a merge patch, though
    /// `application/merge-patch+json` is accepted too. Earlier days keep their rates. A key's first rate in a currency may start in the past unless another key rated
    /// its usage since; a change or removal starts today or later.
    ///
    /// `PATCH /api/v2/rate-cards/{id_or_code}/rates`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update_rates(
        &self,
        id_or_code: &str,
        set_rates: crate::models::SetRates,
        options: impl Into<Option<RateCardsUpdateRatesOptions>>,
    ) -> crate::api::Call<crate::models::RatesSet> {
        let RateCardsUpdateRatesOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::PATCH, "/api/v2/rate-cards/{id_or_code}/rates")
            .with_path_param("id_or_code", id_or_code)
            .with_optional_header_param("Idempotency-Key", idempotency_key)
            .with_body_param(set_rates)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// Unarchive a rate card
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Back on the catalog for new prices. Recorded in its changes; unarchiving a live card changes
    /// nothing.
    ///
    /// `POST /api/v2/rate-cards/{id_or_code}/unarchive`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn unarchive(
        &self,
        id_or_code: &str,
        options: impl Into<Option<RateCardsUnarchiveOptions>>,
    ) -> crate::api::Call<crate::models::RateCard> {
        let RateCardsUnarchiveOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/rate-cards/{id_or_code}/unarchive",
        )
        .with_path_param("id_or_code", id_or_code)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
