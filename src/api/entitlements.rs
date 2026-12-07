// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Entitlements::list_for_customer`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsListForCustomerOptions {
    /// A stored resource of the customer, by id
    pub resource: Option<String>,
    /// With `resource[key]`: a resource, stored or not, by its type's code
    pub resource_type: Option<String>,
    /// With `resource[type]`: the resource's key value
    pub resource_key: Option<String>,
    /// Asserted attributes, as `attributes[<type>.<attribute>]=<value>`; a stored resource's own win
    pub attributes: Option<std::collections::HashMap<String, String>>,
    /// The `ETag` of a previous answer
    pub if_none_match: Option<String>,
}

impl EntitlementsListForCustomerOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            resource: None,
            resource_type: None,
            resource_key: None,
            attributes: None,
            if_none_match: None,
        }
    }

    /// Sets the `resource` query parameter.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Sets the `resource` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource(mut self, resource: Option<String>) -> Self {
        self.resource = resource;
        self
    }

    /// Sets the `resource[type]` query parameter.
    #[must_use]
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(resource_type.into());
        self
    }

    /// Sets the `resource[type]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_type(mut self, resource_type: Option<String>) -> Self {
        self.resource_type = resource_type;
        self
    }

    /// Sets the `resource[key]` query parameter.
    #[must_use]
    pub fn resource_key(mut self, resource_key: impl Into<String>) -> Self {
        self.resource_key = Some(resource_key.into());
        self
    }

    /// Sets the `resource[key]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_key(mut self, resource_key: Option<String>) -> Self {
        self.resource_key = resource_key;
        self
    }

    /// Sets the `attributes` query parameter.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets the `attributes` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_attributes(
        mut self,
        attributes: Option<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = attributes;
        self
    }

    /// Sets the `If-None-Match` header parameter.
    #[must_use]
    pub fn if_none_match(mut self, if_none_match: impl Into<String>) -> Self {
        self.if_none_match = Some(if_none_match.into());
        self
    }

    /// Sets the `If-None-Match` header parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_if_none_match(mut self, if_none_match: Option<String>) -> Self {
        self.if_none_match = if_none_match;
        self
    }
}

/// Query and header parameters of [`Entitlements::retrieve_for_customer`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsRetrieveForCustomerOptions {
    /// A stored resource of the customer, by id
    pub resource: Option<String>,
    /// With `resource[key]`: a resource, stored or not, by its type's code
    pub resource_type: Option<String>,
    /// With `resource[type]`: the resource's key value
    pub resource_key: Option<String>,
    /// Asserted attributes, as `attributes[<type>.<attribute>]=<value>`
    pub attributes: Option<std::collections::HashMap<String, String>>,
}

impl EntitlementsRetrieveForCustomerOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            resource: None,
            resource_type: None,
            resource_key: None,
            attributes: None,
        }
    }

    /// Sets the `resource` query parameter.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Sets the `resource` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource(mut self, resource: Option<String>) -> Self {
        self.resource = resource;
        self
    }

    /// Sets the `resource[type]` query parameter.
    #[must_use]
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(resource_type.into());
        self
    }

    /// Sets the `resource[type]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_type(mut self, resource_type: Option<String>) -> Self {
        self.resource_type = resource_type;
        self
    }

    /// Sets the `resource[key]` query parameter.
    #[must_use]
    pub fn resource_key(mut self, resource_key: impl Into<String>) -> Self {
        self.resource_key = Some(resource_key.into());
        self
    }

    /// Sets the `resource[key]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_key(mut self, resource_key: Option<String>) -> Self {
        self.resource_key = resource_key;
        self
    }

    /// Sets the `attributes` query parameter.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets the `attributes` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_attributes(
        mut self,
        attributes: Option<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = attributes;
        self
    }
}

/// Query and header parameters of [`Entitlements::check_by_query`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsCheckByQueryOptions {
    /// The units about to be used, a decimal string; 1 by default. `0` asks whether the customer
    /// is still within the limit: refused once usage is already past a limit that refuses, as a
    /// credit balance below 0 is.
    pub requested: Option<String>,
    /// A limit counted by your app: the count to check, instead of the last one reported.
    pub current_count: Option<String>,
    /// Adds how each level's value was made (`explain` on each level).
    pub explain: Option<bool>,
    /// A stored resource of the customer, by id
    pub resource: Option<String>,
    /// With `resource[key]`: a resource, stored or not, by its type's code
    pub resource_type: Option<String>,
    /// With `resource[type]`: the resource's key value
    pub resource_key: Option<String>,
    /// Asserted attributes, as `attributes[<type>.<attribute>]=<value>`
    pub attributes: Option<std::collections::HashMap<String, String>>,
}

impl EntitlementsCheckByQueryOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            requested: None,
            current_count: None,
            explain: None,
            resource: None,
            resource_type: None,
            resource_key: None,
            attributes: None,
        }
    }

    /// Sets the `requested` query parameter.
    #[must_use]
    pub fn requested(mut self, requested: impl Into<String>) -> Self {
        self.requested = Some(requested.into());
        self
    }

    /// Sets the `requested` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_requested(mut self, requested: Option<String>) -> Self {
        self.requested = requested;
        self
    }

    /// Sets the `current_count` query parameter.
    #[must_use]
    pub fn current_count(mut self, current_count: impl Into<String>) -> Self {
        self.current_count = Some(current_count.into());
        self
    }

    /// Sets the `current_count` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_current_count(mut self, current_count: Option<String>) -> Self {
        self.current_count = current_count;
        self
    }

    /// Sets the `explain` query parameter.
    #[must_use]
    pub fn explain(mut self, explain: impl Into<bool>) -> Self {
        self.explain = Some(explain.into());
        self
    }

    /// Sets the `explain` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_explain(mut self, explain: Option<bool>) -> Self {
        self.explain = explain;
        self
    }

    /// Sets the `resource` query parameter.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<String>) -> Self {
        self.resource = Some(resource.into());
        self
    }

    /// Sets the `resource` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource(mut self, resource: Option<String>) -> Self {
        self.resource = resource;
        self
    }

    /// Sets the `resource[type]` query parameter.
    #[must_use]
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = Some(resource_type.into());
        self
    }

    /// Sets the `resource[type]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_type(mut self, resource_type: Option<String>) -> Self {
        self.resource_type = resource_type;
        self
    }

    /// Sets the `resource[key]` query parameter.
    #[must_use]
    pub fn resource_key(mut self, resource_key: impl Into<String>) -> Self {
        self.resource_key = Some(resource_key.into());
        self
    }

    /// Sets the `resource[key]` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resource_key(mut self, resource_key: Option<String>) -> Self {
        self.resource_key = resource_key;
        self
    }

    /// Sets the `attributes` query parameter.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets the `attributes` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_attributes(
        mut self,
        attributes: Option<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = attributes;
        self
    }
}

/// Query and header parameters of [`Entitlements::report_usage`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct EntitlementsReportUsageOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl EntitlementsReportUsageOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`Entitlements::list_history`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct EntitlementsListHistoryOptions {
    /// How many items, 1 to 100; 20 by default.
    pub limit: Option<i32>,
    /// The `next_cursor` of the previous page; omit it for the first page. Send it back as is, with the same filters and `order`: pages never repeat or skip an item as the list changes. A cursor from another list is refused (`422 validation_failed`, `invalid` at `after`).
    pub after: Option<String>,
}

impl EntitlementsListHistoryOptions {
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

/// The entitlements API, from the client's
/// [`entitlements`](crate::api::Meteroid::entitlements).
#[derive(Clone)]
pub struct Entitlements {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Entitlements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Entitlements")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Entitlements {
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

    /// The overrides API, with the options of this one.
    #[must_use]
    pub fn overrides(&self) -> super::EntitlementsOverrides {
        super::EntitlementsOverrides::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// List what a customer may use
    ///
    /// Every feature, for the customer and for the resource named by `resource` (a stored
    /// resource's id) or `resource[type]` and `resource[key]`. The `ETag` changes with values, not
    /// usage: send it as `If-None-Match` for a `304`. Usage that cannot be read leaves out `used`,
    /// with the warning `usage_unavailable`.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/entitlements`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_for_customer(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<EntitlementsListForCustomerOptions>>,
    ) -> crate::api::Call<crate::models::EntitlementSnapshot> {
        let EntitlementsListForCustomerOptions {
            resource,
            resource_type,
            resource_key,
            attributes,
            if_none_match,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/entitlements",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("resource", resource)
        .with_optional_query_param("resource[type]", resource_type)
        .with_optional_query_param("resource[key]", resource_key)
        .with_structured_query_param("attributes", attributes, true, true)
        .with_optional_header_param("If-None-Match", if_none_match)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Check an entitlement
    ///
    /// Whether the customer may use `requested` more of a feature now. The customer and the
    /// `resource`, if named, must both allow. A limit that bills overage never refuses: `in_overage`
    /// says the request goes past it. If a refusing limit's usage cannot be read, the check refuses
    /// with `usage_unavailable` (`reason_type: unavailable`) and a `retry_at` 30 seconds ahead.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/entitlements/check`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn check(
        &self,
        id_or_external_id: &str,
        check_entitlement: crate::models::CheckEntitlement,
    ) -> crate::api::Call<crate::models::EntitlementCheck> {
        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/entitlements/check",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_body_param(check_entitlement)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get what a customer may use of a feature
    ///
    /// One feature of the snapshot (code or id), with the same query and the same warnings; it
    /// carries no `ETag`.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/entitlements/{feature}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve_for_customer(
        &self,
        id_or_external_id: &str,
        feature: &str,
        options: impl Into<Option<EntitlementsRetrieveForCustomerOptions>>,
    ) -> crate::api::Call<crate::models::CustomerEntitlementRead> {
        let EntitlementsRetrieveForCustomerOptions {
            resource,
            resource_type,
            resource_key,
            attributes,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/entitlements/{feature}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("feature", feature)
        .with_optional_query_param("resource", resource)
        .with_optional_query_param("resource[type]", resource_type)
        .with_optional_query_param("resource[key]", resource_key)
        .with_structured_query_param("attributes", attributes, true, true)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Check an entitlement (GET)
    ///
    /// The `GET` form of `POST …/entitlements/check`, its inputs as query parameters: `resource`
    /// (an id) or `resource[type]` and `resource[key]`, and `attributes[<type>.<attribute>]=<value>`.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/entitlements/{feature}/check`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn check_by_query(
        &self,
        id_or_external_id: &str,
        feature: &str,
        options: impl Into<Option<EntitlementsCheckByQueryOptions>>,
    ) -> crate::api::Call<crate::models::EntitlementCheck> {
        let EntitlementsCheckByQueryOptions {
            requested,
            current_count,
            explain,
            resource,
            resource_type,
            resource_key,
            attributes,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/entitlements/{feature}/check",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("feature", feature)
        .with_optional_query_param("requested", requested)
        .with_optional_query_param("current_count", current_count)
        .with_optional_query_param("explain", explain)
        .with_optional_query_param("resource", resource)
        .with_optional_query_param("resource[type]", resource_type)
        .with_optional_query_param("resource[key]", resource_key)
        .with_structured_query_param("attributes", attributes, true, true)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Report usage counted by your app
    ///
    /// For a limit your app counts: `set` the count, or `add` to it, for the customer or one
    /// resource. An `Idempotency-Key` is required and kept with the count for the tenant's retention
    /// (7 days by default): a retry answers its first count, applying nothing. A report older than
    /// the last `set` is recorded and changes nothing.
    ///
    /// `POST /api/v2/customers/{id_or_external_id}/entitlements/{feature}/usage`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn report_usage(
        &self,
        id_or_external_id: &str,
        feature: &str,
        report_usage: crate::models::ReportUsage,
        options: EntitlementsReportUsageOptions,
    ) -> crate::api::Call<crate::models::AppCount> {
        let EntitlementsReportUsageOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/customers/{id_or_external_id}/entitlements/{feature}/usage",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("feature", feature)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(report_usage)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get an entitlement
    ///
    /// The open version of a row, whatever owns it: a feature's defaults, a plan version, an add-on,
    /// a subscription or a customer. A revoked row is not found; its history still reads.
    ///
    /// `GET /api/v2/entitlements/{id}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(&self, id: &str) -> crate::api::Call<crate::models::Entitlement> {
        crate::request::Request::new(http::Method::GET, "/api/v2/entitlements/{id}")
            .with_path_param("id", id)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    fn list_history_request(
        &self,
        id: &str,
        options: impl Into<Option<EntitlementsListHistoryOptions>>,
    ) -> crate::api::Call<crate::models::EntitlementHistory> {
        let EntitlementsListHistoryOptions { limit, after } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/entitlements/{id}/history")
            .with_path_param("id", id)
            .with_optional_query_param("limit", limit)
            .with_optional_query_param("after", after)
            .with_options(&self.options)
            .json(&self.cfg)
    }

    /// List an entitlement's history
    ///
    /// Every version of the row, newest first: each edit revoked the version before it, and a
    /// revoked row's last version carries `revoked_at` and `revoked_by`.
    ///
    /// `GET /api/v2/entitlements/{id}/history`, a page at a time: awaiting the call gives the first
    /// [`Page`](crate::api::Page), [`items`](crate::api::PageCall::items) every
    /// [`Entitlement`](crate::models::Entitlement) across pages
    /// and [`pages`](crate::api::PageCall::pages) every page.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn list_history(
        &self,
        id: &str,
        options: impl Into<Option<EntitlementsListHistoryOptions>>,
    ) -> crate::api::PageCall<crate::models::EntitlementHistory, crate::models::Entitlement> {
        static WALK: crate::api::pagination::Walk<EntitlementsListHistoryOptions> =
            crate::api::pagination::Walk::Cursor {
                get: |options| options.after.clone(),
                set: |options, cursor| options.after = Some(cursor),
                before: None,
            };
        let id = id.to_string();
        let this = self.clone();
        let call =
            move |options: EntitlementsListHistoryOptions| this.list_history_request(&id, options);
        crate::api::PageCall::new(
            options.into().unwrap_or_default(),
            WALK,
            crate::api::pages::ENTITLEMENTS_LIST_HISTORY,
            call,
        )
    }

    /// List what a subscription grants
    ///
    /// Each feature the subscription includes, with the value deciding at its level (another
    /// subscription's when it decides, this one's own then in `own_grant`), its policy and its usage,
    /// then the features no subscription includes (defaults and overrides). Not paged: a tenant's
    /// features are its catalog.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/entitlements`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn list_for_subscription(
        &self,
        id_or_external_id: &str,
    ) -> crate::api::Call<crate::models::SubscriptionEntitlementList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/entitlements",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get what a subscription grants of a feature
    ///
    /// The feature (code or id) as the subscription's list reads it: one entry per level it is
    /// included at, sorted by resource. A feature the list does not hold is not found.
    ///
    /// `GET /api/v2/subscriptions/{id_or_external_id}/entitlements/{feature}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve_for_subscription(
        &self,
        id_or_external_id: &str,
        feature: &str,
    ) -> crate::api::Call<crate::models::SubscriptionEntitlementList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/subscriptions/{id_or_external_id}/entitlements/{feature}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("feature", feature)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
