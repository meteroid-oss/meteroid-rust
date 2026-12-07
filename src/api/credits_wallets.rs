// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`CreditsWallets::check`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct CreditsWalletsCheckOptions {
    /// An ISO 4217 currency; the customer's own when neither it nor `credit_unit` is sent.
    pub currency: Option<String>,
    /// Checks the wallet of this credit unit (its code) instead of a currency.
    pub credit_unit: Option<String>,
    /// Checks only the credit that can pay for this product (code or id): credit not restricted
    /// to products, and credit restricted to it.
    pub product: Option<String>,
    /// Checks only the credit this subscription (id or external id) can spend, net of its own
    /// usage no credit pays: `allowed` is then the decision the access gate makes for that
    /// subscription's usage.
    pub subscription: Option<String>,
}

impl CreditsWalletsCheckOptions {
    /// Options with no parameter set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            currency: None,
            credit_unit: None,
            product: None,
            subscription: None,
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

    /// Sets the `product` query parameter.
    #[must_use]
    pub fn product(mut self, product: impl Into<String>) -> Self {
        self.product = Some(product.into());
        self
    }

    /// Sets the `product` query parameter, or unsets it with `None`.
    #[must_use]
    pub fn maybe_product(mut self, product: Option<String>) -> Self {
        self.product = product;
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
}

/// The credits wallets API, from
/// [`Credits::wallets`](crate::api::Credits::wallets).
#[derive(Clone)]
pub struct CreditsWallets {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for CreditsWallets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreditsWallets")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl CreditsWallets {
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

    /// List a customer's wallets
    ///
    /// The customer's credit per currency and credit unit: on account, upcoming, its balance after the
    /// usage not invoiced yet, with each wallet's alerts and automatic top-up. Credit pays usage from
    /// when it takes effect: usage of a period that ended before it, back-billed later, stays due
    /// (back-billed fixed fees are paid).
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/wallets`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn list(&self, id_or_external_id: &str) -> crate::api::Call<crate::models::WalletList> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/wallets",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Check a customer's wallet
    ///
    /// Plan feature.
    ///
    /// Whether the customer's prepaid credit still covers them, net of uninvoiced usage. Refuses
    /// only when usage stops at zero credit; otherwise `exhausted` flags an empty balance. Pass
    /// `subscription` if the customer has several: credit is per subscription. Lags usage by up to
    /// a minute (seconds near zero) and is cached a second: gate access with it, never bill from it.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/wallets/check`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 422, 429, 500, 503).
    pub fn check(
        &self,
        id_or_external_id: &str,
        options: impl Into<Option<CreditsWalletsCheckOptions>>,
    ) -> crate::api::Call<crate::models::WalletCheck> {
        let CreditsWalletsCheckOptions {
            currency,
            credit_unit,
            product,
            subscription,
        } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/wallets/check",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_optional_query_param("currency", currency)
        .with_optional_query_param("credit_unit", credit_unit)
        .with_optional_query_param("product", product)
        .with_optional_query_param("subscription", subscription)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Get a customer's wallet
    ///
    /// The customer's credit in one currency or credit unit, as its wallets list it. The customer's
    /// own currency always has one, even empty; another currency or credit unit has one once credit
    /// was granted, bought or configured in it.
    ///
    /// `GET /api/v2/customers/{id_or_external_id}/wallets/{wallet}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 429, 500, 503).
    pub fn retrieve(
        &self,
        id_or_external_id: &str,
        wallet: &str,
    ) -> crate::api::Call<crate::models::Wallet> {
        crate::request::Request::new(
            http::Method::GET,
            "/api/v2/customers/{id_or_external_id}/wallets/{wallet}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("wallet", wallet)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// Configure a wallet
    ///
    /// A merge patch of the settings of the customer's wallet in a currency or a credit unit: whether
    /// usage stops once its credit is used up, the balances alerting, its automatic top-up and agreed
    /// price per credit. Opens the wallet when it does not exist yet.
    ///
    /// `PATCH /api/v2/customers/{id_or_external_id}/wallets/{wallet}`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn update(
        &self,
        id_or_external_id: &str,
        wallet: &str,
        update_wallet: crate::models::UpdateWallet,
    ) -> crate::api::Call<crate::models::Wallet> {
        crate::request::Request::new(
            http::Method::PATCH,
            "/api/v2/customers/{id_or_external_id}/wallets/{wallet}",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("wallet", wallet)
        .with_body_param(update_wallet)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
