// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`Checks::check_entitlement`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ChecksCheckEntitlementOptions {
    /// Units about to be consumed. Defaults to 1. `0` asks whether the customer is still within
    /// the limit: refused once usage is already past a limit that refuses, as a credit balance
    /// below 0 is.
    pub requested: Option<rust_decimal::Decimal>,
    /// Limits counted by your app: replaces the stored count for this request. Server key only.
    pub current_count: Option<rust_decimal::Decimal>,
    /// Adds how each level's value was built. Server key only.
    pub explain: Option<bool>,
    /// Deprecated: also applies that subscription's credit at zero, as before.
    /// The subscription deciding the feature still answers for its value.
    pub subscription_id: Option<String>,
    /// At most one resource, as `resources[<key>]=<value>`
    pub resources: Option<std::collections::HashMap<String, String>>,
    /// Asserted attributes, as `attributes[<type>.<attribute>]=<value>`
    pub attributes: Option<std::collections::HashMap<String, String>>,
    /// No longer supported: limits are not grouped, and a check sending `group[<property>]` is refused with 400
    pub group: Option<std::collections::HashMap<String, String>>,
}

impl ChecksCheckEntitlementOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            requested: None,
            current_count: None,
            explain: None,
            subscription_id: None,
            resources: None,
            attributes: None,
            group: None,
        }
    }

    /// Sets the `requested` query parameter.
    #[must_use]
    pub fn requested(mut self, requested: impl Into<rust_decimal::Decimal>) -> Self {
        self.requested = Some(requested.into());
        self
    }

    /// Sets the `requested` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_requested(mut self, requested: Option<rust_decimal::Decimal>) -> Self {
        self.requested = requested;
        self
    }

    /// Sets the `current_count` query parameter.
    #[must_use]
    pub fn current_count(mut self, current_count: impl Into<rust_decimal::Decimal>) -> Self {
        self.current_count = Some(current_count.into());
        self
    }

    /// Sets the `current_count` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_current_count(mut self, current_count: Option<rust_decimal::Decimal>) -> Self {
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

    /// Sets the `subscription_id` query parameter.
    #[must_use]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(subscription_id.into());
        self
    }

    /// Sets the `subscription_id` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_subscription_id(mut self, subscription_id: Option<String>) -> Self {
        self.subscription_id = subscription_id;
        self
    }

    /// Sets the `resources` query parameter.
    #[must_use]
    pub fn resources(
        mut self,
        resources: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.resources = Some(resources.into());
        self
    }

    /// Sets the `resources` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_resources(
        mut self,
        resources: Option<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.resources = resources;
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

    /// Sets the `group` query parameter.
    #[must_use]
    pub fn group(mut self, group: impl Into<std::collections::HashMap<String, String>>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Sets the `group` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_group(mut self, group: Option<std::collections::HashMap<String, String>>) -> Self {
        self.group = group;
        self
    }
}

/// The checks API, from the client's
/// [`checks`](crate::api::Meteroid::checks).
#[derive(Clone)]
pub struct Checks {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Checks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checks")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Checks {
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

    /// Check customer entitlement
    ///
    /// Beta: this operation may change in a minor release.
    ///
    /// Plan feature.
    ///
    /// Whether the customer may consume `requested` more of a feature right now, at every level of
    /// the path: the customer, and the resource named by `resources[<key>]=<value>`, with asserted
    /// attributes as `attributes[<type>.<attribute>]=<value>`. Each level answers from its own value
    /// and usage, and all must allow. A limit that allows overage never refuses: `in_overage` tells
    /// when the request goes beyond it. Usage that cannot be read refuses a limit that denies with
    /// `USAGE_UNAVAILABLE` (`reason_type: unavailable`), and warns `usage_unavailable`. `explain` and
    /// `current_count` take a server key.
    ///
    /// Beta: the request and response shapes of this endpoint may change before general availability.
    ///
    /// `GET /api/v1/customers/{id_or_alias}/entitlements/{feature_id_or_code}/check`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`RestErrorResponse`](crate::models::RestErrorResponse) (400, 401, 404, 429, 500, 503, other statuses).
    pub fn check_entitlement(
        &self,
        id_or_alias: &str,
        feature_id_or_code: &str,
        options: impl Into<Option<ChecksCheckEntitlementOptions>>,
    ) -> crate::api::Call<crate::models::EntitlementCheck> {
        let ChecksCheckEntitlementOptions {
            requested,
            current_count,
            explain,
            subscription_id,
            resources,
            attributes,
            group,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v1/customers/{id_or_alias}/entitlements/{feature_id_or_code}/check",
        )
        .with_path_param("id_or_alias", id_or_alias)
        .with_path_param("feature_id_or_code", feature_id_or_code)
        .with_optional_query_param("requested", requested)
        .with_optional_query_param("current_count", current_count)
        .with_optional_query_param("explain", explain)
        .with_optional_query_param("subscription_id", subscription_id)
        .with_structured_query_param("resources", resources, true, true)
        .with_structured_query_param("attributes", attributes, true, true)
        .with_structured_query_param("group", group, true, true)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
