// this file is @generated
#![allow(clippy::doc_markdown, clippy::default_trait_access)]

#[allow(unused_imports, clippy::wildcard_imports)]
use crate::{error::Result, models::*, Configuration};

/// The webhooks API, from the client's
/// [`webhooks`](crate::api::Meteroid::webhooks).
#[derive(Clone)]
pub struct Webhooks {
    cfg: std::sync::Arc<Configuration>,
    options: crate::api::RequestOptions,
}

impl std::fmt::Debug for Webhooks {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Webhooks")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl Webhooks {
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

    /// The deliveries API, with the options of this one.
    #[must_use]
    pub fn deliveries(&self) -> super::WebhooksDeliveries {
        super::WebhooksDeliveries::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The endpoints API, with the options of this one.
    #[must_use]
    pub fn endpoints(&self) -> super::WebhooksEndpoints {
        super::WebhooksEndpoints::new(self.cfg.clone()).with_options(self.options.clone())
    }

    /// The events API, with the options of this one.
    #[must_use]
    pub fn events(&self) -> super::WebhooksEvents {
        super::WebhooksEvents::new(self.cfg.clone()).with_options(self.options.clone())
    }
}
