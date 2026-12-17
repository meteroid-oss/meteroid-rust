// this file is @generated
//! The generated tests: every call gets a canned response from a mock middleware.
#![allow(deprecated)]
mod add_ons;
mod adoption;
mod ai;
mod cancellation_flow;
mod cancellation_flow_retention_offers;
mod cancellation_flow_retention_reasons;
mod checkout_sessions;
mod connected_accounts;
mod coupons;
mod credit_notes;
mod credit_units;
mod credits;
mod credits_grants;
mod credits_wallets;
mod custom_property_definitions;
mod customers;
mod customers_payment_methods;
mod entitlements;
mod entitlements_overrides;
mod events;
mod feature_requests;
mod features;
mod invoices;
mod invoicing_entities;
mod licenses;
mod managed_quantities;
mod me;
mod metrics;
mod oauth_apps;
mod offers;
mod plans;
mod plans_draft;
mod plans_entitlements;
mod pricing_pages;
mod product_families;
mod products;
mod quotes;
mod rate_cards;
mod resource_types;
mod resources;
mod rollouts;
mod spend_limits;
mod subscriptions;
mod subscriptions_amendments;
mod subscriptions_coupons;
mod subscriptions_end_term_early;
mod subscriptions_levels;
mod subscriptions_plan_change;
mod subscriptions_quantities;
mod subscriptions_scheduled_changes;
mod subscriptions_timeline;
mod subscriptions_trial;
mod tenant_api;
mod usage;
mod webhooks_deliveries;
mod webhooks_endpoints;
mod webhooks_events;

use std::sync::{Arc, Mutex};

use meteroid_rs::api::{
    http::{header::CONTENT_TYPE, HeaderMap, HeaderValue, StatusCode},
    middleware::{BoxError, BoxFuture, Middleware, Next, Request, Response},
    Bytes, Meteroid,
};

/// Answers every request with the same response, recording the method and path of each.
struct Mock {
    status: u16,
    content_type: Option<&'static str>,
    body: &'static str,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Middleware for Mock {
    fn handle<'a>(
        &'a self,
        request: Request,
        _next: Next<'a>,
    ) -> BoxFuture<'a, Result<Response, BoxError>> {
        let call = format!("{} {}", request.method(), request.uri().path());
        self.requests.lock().unwrap().push(call);
        let mut headers = HeaderMap::new();
        if let Some(content_type) = self.content_type {
            headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
        }
        let status = StatusCode::from_u16(self.status).unwrap();
        let response =
            Response::buffered(status, headers, Bytes::from_static(self.body.as_bytes()));
        Box::pin(async move { Ok(response) })
    }
}

/// A client answering every request with this response, and the method and path of each request.
fn mock(
    status: u16,
    content_type: Option<&'static str>,
    body: &'static str,
) -> (Meteroid, Arc<Mutex<Vec<String>>>) {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = Meteroid::builder()
        .base_url("http://localhost")
        .max_retries(0)
        .middleware(Mock {
            status,
            content_type,
            body,
            requests: requests.clone(),
        })
        .build()
        .unwrap();
    (client, requests)
}

/// The `T` that JSON `text` holds.
#[allow(dead_code)]
fn decode<T: serde::de::DeserializeOwned>(text: &str) -> T {
    serde_json::from_str(text).unwrap()
}
