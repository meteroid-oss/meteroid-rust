// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CustomersPaymentMethods::list`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CustomersPaymentMethodsListOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
    /// `desc`, newest first (the default), or `asc`, oldest first. Send the same one with each
    /// page's cursor.
    pub order: Option<Order>,
}

impl CustomersPaymentMethodsListOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            limit: None,
            after: None,
            order: None,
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

/// The customers payment methods API, from
/// [`Customers::payment_methods`](crate::api::Customers::payment_methods).
#[derive(Clone)]
pub struct CustomersPaymentMethods {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CustomersPaymentMethods {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CustomersPaymentMethods")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CustomersPaymentMethods {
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
        options: impl Into<Option<CustomersPaymentMethodsListOptions>>,
    ) -> crate::api::Call<crate::models::PaymentMethodList> {
        let CustomersPaymentMethodsListOptions {
            limit,
            after,
            order,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/payment-methods",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("limit", limit)
        .with_optional_query_param("after", after)
        .with_optional_query_param("order", order)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// List a customer's payment methods
    ///
    /// The instruments the customer saved and has not removed, newest first unless `order=asc`,
    /// paged by cursor. A customer adds one through checkout or the portal.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/payment-methods`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`PaymentMethod`](crate::models::PaymentMethod) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CustomersPaymentMethodsListOptions>>,
    ) -> crate::api::PageCall<crate::models::PaymentMethodList, crate::models::PaymentMethod> {
        static WALK: crate::api::pagination::Walk<CustomersPaymentMethodsListOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id_or_external_id = id_or_external_id.to_string();
        let this = self.clone();
        let call = move |options: CustomersPaymentMethodsListOptions| {
            this.list_request(&id_or_external_id, options)
        };
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::CUSTOMERS_PAYMENT_METHODS_LIST,
            call,
        )
    }

    /// Get a customer's payment method
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/payment-methods/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        id: &str,
    ) -> crate::api::Call<crate::models::PaymentMethod> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/payment-methods/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Remove a customer's payment method
    ///
    /// Detaches it at the payment provider, which can no longer charge it. When it was the default,
    /// the customer's newest usable method becomes the default. A subscription it paid falls back to
    /// the customer's other methods, or to dunning when none is left. Removing it again is a no-op.
    ///
    /// `DELETE /api/v2/customers/{id_or_external_id}/payment-methods/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn delete(&self, id_or_external_id: &str, id: &str) -> crate::api::Call<()> {
        crate::request::Request::new(
            http::Method::DELETE,
            "/api/v2/customers/{id_or_external_id}/payment-methods/{id}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("id", id)
        .with_options(&self.options)
        .empty(&self.cfg)
    }
}
