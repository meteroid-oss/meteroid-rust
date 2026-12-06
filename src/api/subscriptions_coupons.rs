// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// Query and header parameters of [`SubscriptionsCoupons::redeem`], built
/// with the required ones by [`new`](Self::new).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct SubscriptionsCouponsRedeemOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: String,
}

impl SubscriptionsCouponsRedeemOptions {
    /// Options with the required parameters set.
    #[must_use]
    pub fn new(idempotency_key: impl Into<String>) -> Self {
        Self {
            idempotency_key: idempotency_key.into(),
        }
    }
}

/// Query and header parameters of [`SubscriptionsCoupons::end`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct SubscriptionsCouponsEndOptions {
    /// Makes a retry safe on operations whose `x-idempotency` is `required` (`400 idempotency_key_required` without it) or `optional`. Kept 24 hours.
    /// - Same key and request: the first response is replayed (`Idempotent-Replayed: true`), or `409 idempotency_response_not_kept` if it was not kept (it held a secret, or was larger than 512 KB); read the resource by the problem's `id`.
    /// - Same key, other request: `422 idempotency_key_reused`.
    /// - First still running: `409 idempotency_request_in_progress`.
    /// - First applied, response lost: `409 idempotency_response_lost`; read the resource.
    pub idempotency_key: Option<String>,
}

impl SubscriptionsCouponsEndOptions {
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

/// The subscriptions coupons API, from
/// [`Subscriptions::coupons`](crate::api::Subscriptions::coupons).
#[derive(Clone)]
pub struct SubscriptionsCoupons {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for SubscriptionsCoupons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SubscriptionsCoupons")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl SubscriptionsCoupons {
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

    /// Redeem a coupon on a subscription
    ///
    /// Plan feature.
    ///
    /// Redeems a coupon's code on a running subscription (active or in its trial, no cancellation or
    /// plan change pending) now, with every check a code takes: its own discount, or the offer it
    /// gives, from today, discounts from the next period. Counted on the coupon.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/coupons`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn redeem(
        &self,
        id_or_external_id: &str,
        redeem_coupon: crate::models::RedeemCoupon,
        options: SubscriptionsCouponsRedeemOptions,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsCouponsRedeemOptions { idempotency_key } = options;

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/coupons",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_header_param("Idempotency-Key", &idempotency_key)
        .with_body_param(redeem_coupon)
        .with_options(&self.options)
        .json(&self.cfg)
    }

    /// End a coupon's redemption on a subscription
    ///
    /// Ends what the code redeemed on the subscription gives, now: its own discount (and its funded
    /// credit), or every grant of the offer it gave, as ending each grant does. `{coupon}` is the
    /// coupon's id or its code, as the subscription's `coupons` list it.
    ///
    /// `POST /api/v2/subscriptions/{id_or_external_id}/coupons/{coupon}/end`.
    ///
    /// # Errors
    ///
    /// An API error's body is [`Problem`](crate::models::Problem) (400, 401, 403, 404, 409, 422, 429, 500, 503).
    pub fn end(
        &self,
        id_or_external_id: &str,
        coupon: &str,
        options: impl Into<Option<SubscriptionsCouponsEndOptions>>,
    ) -> crate::api::Call<crate::models::Subscription> {
        let SubscriptionsCouponsEndOptions { idempotency_key } = options.into().unwrap_or_default();

        crate::request::Request::new(
            http::Method::POST,
            "/api/v2/subscriptions/{id_or_external_id}/coupons/{coupon}/end",
        )
        .with_path_param("id_or_external_id", id_or_external_id)
        .with_path_param("coupon", coupon)
        .with_optional_header_param("Idempotency-Key", idempotency_key)
        .with_options(&self.options)
        .json(&self.cfg)
    }
}
