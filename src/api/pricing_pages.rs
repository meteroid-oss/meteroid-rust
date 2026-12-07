// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`PricingPages::retrieve`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct PricingPagesRetrieveOptions {
    /// A currency the ladder is sold in; the default when left out or not sold in.
    pub currency: Option<String>,
    /// An option alias of the page's switch; the first when left out or not on it.
    pub option: Option<String>,
}

impl PricingPagesRetrieveOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            currency: None,
            option: None,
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

    /// Sets the `option` query parameter.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(option.into());
        self
    }

    /// Sets the `option` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_option(mut self, option: Option<String>) -> Self {
        self.option = option;
        self
    }
}

/// The pricing pages API, from the client's
/// [`pricing_pages`](crate::api::Meteroid::pricing_pages).
#[derive(Clone)]
pub struct PricingPages {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for PricingPages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PricingPages")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl PricingPages {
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

    /// Get a pricing page
    ///
    /// The product family's self-serve ladder priced in one currency and one option, card by card.
    /// A plan is on it once it has a `listing.self_serve_rank` (`PATCH /api/v2/plans/{id}`), a
    /// published version and is not archived; one with no price in the page's currency is left out,
    /// unless sales-led. With no plan ranked, `cards` is empty.
    ///
    /// `GET /api/v2/pricing-pages/{family}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn retrieve(
        &self,
        family: &str,
        options: impl Into<Option<PricingPagesRetrieveOptions>>,
    ) -> crate::api::Call<crate::models::PricingPage> {
        let PricingPagesRetrieveOptions { currency, option } = options.into().unwrap_or_default();

        crate::request::Request::new(http::Method::GET, "/api/v2/pricing-pages/{family}")
            .with_path_param("family", family)
            .with_optional_query_param("currency", currency)
            .with_optional_query_param("option", option)
            .with_options(&self.options)
            .json(&self.cfg)
    }
}
