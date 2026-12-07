// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CreditsGrants::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditsGrantsListOptions {
    /// Only the grants in this currency (ISO 4217).
    pub currency: Option<String>,
    /// Only the grants in this credit unit (its code); excludes `currency`.
    pub credit_unit: Option<String>,
    /// Only the grants in one of these statuses: repeat the parameter for several
    /// (`?status=pending&status=active`).
    pub status: Option<Vec<GrantStatus>>,
    /// Only the grants that belong to this subscription, by id or external id.
    pub subscription: Option<String>,
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl CreditsGrantsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            currency: None,
            credit_unit: None,
            status: None,
            subscription: None,
            limit: None,
            after: None,
        }
    }

    /// Sets the `currency` query parameter.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(currency.into());
        self
    }

    /// Sets the `currency` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_currency(mut self, currency: Option<String>) -> Self {
        self.currency = currency;
        self
    }

    /// Sets the `credit_unit` query parameter.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }

    /// Sets the `credit_unit` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_credit_unit(mut self, credit_unit: Option<String>) -> Self {
        self.credit_unit = credit_unit;
        self
    }

    /// Sets the `status` query parameter.
    #[must_use]
    pub fn status(mut self, status: impl Into<Vec<GrantStatus>>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets the `status` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_status(mut self, status: Option<Vec<GrantStatus>>) -> Self {
        self.status = status;
        self
    }

    /// Sets the `subscription` query parameter.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(subscription.into());
        self
    }

    /// Sets the `subscription` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_subscription(mut self, subscription: Option<String>) -> Self {
        self.subscription = subscription;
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
}

/// Query and header parameters of [`CreditsGrants::create`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct CreditsGrantsCreateOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl CreditsGrantsCreateOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// The credits grants API, from
/// [`Credits::grants`](crate::api::Credits::grants).
#[derive(Clone)]
pub struct CreditsGrants {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CreditsGrants {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreditsGrants")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CreditsGrants {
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
        id_or_external_id: &str,
        options: impl Into<Option<CreditsGrantsListOptions>>,
    ) -> crate::api::Call<crate::models::CustomerCreditGrantList> {
        let CreditsGrantsListOptions {
            currency,
            credit_unit,
            status,
            subscription,
            limit,
            after,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/credit-grants",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("currency", currency)
        .with_optional_query_param("credit_unit", credit_unit)
        .with_optional_exploded_query_param("status", status)
        .with_optional_query_param("subscription", subscription)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's credit grants
    ///
    /// Newest first, in every currency and credit unit unless filtered. Paged by cursor: a grant
    /// recorded meanwhile is on the first page, and shifts none of the others.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/credit-grants`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`CustomerCreditGrant`](crate::models::CustomerCreditGrant) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CreditsGrantsListOptions>>,
    ) -> crate::api::PageCall<
        crate::models::CustomerCreditGrantList,
        crate::models::CustomerCreditGrant,
    > {
        static WALK: crate::api::pagination::Walk<CreditsGrantsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call =
            move |options: CreditsGrantsListOptions| this.list_request(&id_or_external_id, options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CREDITS_GRANTS_LIST,
            call,
        )
    }

    /// Grant credit
    ///
    /// Credit given (`promotional`), or paid for outside of Meteroid (`paid`), without charging or
    /// invoicing. Credit pays usage from when it takes effect: usage of a period that ended before it,
    /// back-billed later, stays due (back-billed fixed fees are paid). An `Idempotency-Key` is
    /// required.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/credit-grants`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn create(
        &self,
        id_or_external_id: &str,
        create_credit_grant: crate::models::CreateCreditGrant,
        options: CreditsGrantsCreateOptions,
    ) -> crate::api::Call<crate::models::CustomerCreditGrant> {
        let CreditsGrantsCreateOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/credit-grants",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(create_credit_grant)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a customer's credit grant
    ///
    /// As the customer's credit grants list it: what is left of it, its state now, what it pays.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/credit-grants/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        id: &str,
    ) -> crate::api::Call<crate::models::CustomerCreditGrant> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/credit-grants/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
