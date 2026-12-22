# Changelog

## [2.8.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.7.0...v2.8.0) (2026-12-22)


### Bug Fixes

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#62](https://github.com/meteroid-oss/meteroid-rust/issues/62)) ([cf90a1e](https://github.com/meteroid-oss/meteroid-rust/commit/cf90a1e5cf0b42c5ed47662cfe9cff40e4de3c98))

## [2.7.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.6.0...v2.7.0) (2026-12-20)


### Features

* **api:** add `GET /api/v2/customers/{id_or_external_id}/payment-method-options`, `POST /api/v2/customers/{id_or_external_id}/payment-method-setups` ([0e07bf8](https://github.com/meteroid-oss/meteroid-rust/commit/0e07bf82ccb94a787e622d9d37f94718765dab41))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#60](https://github.com/meteroid-oss/meteroid-rust/issues/60)) ([0e07bf8](https://github.com/meteroid-oss/meteroid-rust/commit/0e07bf82ccb94a787e622d9d37f94718765dab41))

## [2.6.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.5.0...v2.6.0) (2026-12-17)


### Features

* **api:** update `POST /api/v2/customers/{id_or_external_id}/portal-token` ([a6b84ef](https://github.com/meteroid-oss/meteroid-rust/commit/a6b84ef492bae9fd8ff7f4eb6563b50df6e6734b))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#58](https://github.com/meteroid-oss/meteroid-rust/issues/58)) ([a6b84ef](https://github.com/meteroid-oss/meteroid-rust/commit/a6b84ef492bae9fd8ff7f4eb6563b50df6e6734b))

## [2.5.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.4.0...v2.5.0) (2026-12-17)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#56](https://github.com/meteroid-oss/meteroid-rust/issues/56))
* **api:** `GET /api/v2/webhooks/events`: added `#/components/schemas/InvoiceMarkedUncollectibleEvent` to the `data/items/` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v2/webhooks/events/{id}`: added `#/components/schemas/InvoiceMarkedUncollectibleEvent` to the response body `oneOf` list for the response status `200`

### Features

* **api:** `GET /api/v2/webhooks/events/{id}`: added `#/components/schemas/InvoiceMarkedUncollectibleEvent` to the response body `oneOf` list for the response status `200` ([85e203c](https://github.com/meteroid-oss/meteroid-rust/commit/85e203c69f9fe89e5f804feaf50a8c41df51bfda))
* **api:** `GET /api/v2/webhooks/events`: added `#/components/schemas/InvoiceMarkedUncollectibleEvent` to the `data/items/` response property `oneOf` list for the response status `200` ([85e203c](https://github.com/meteroid-oss/meteroid-rust/commit/85e203c69f9fe89e5f804feaf50a8c41df51bfda))
* **api:** update `GET /api/v2/webhooks/endpoints`, `GET /api/v2/webhooks/endpoints/{id}`, `GET /api/v2/webhooks/events`, `GET /api/v2/webhooks/events/{id}`, `PATCH /api/v2/webhooks/endpoints/{id}` and 3 more ([85e203c](https://github.com/meteroid-oss/meteroid-rust/commit/85e203c69f9fe89e5f804feaf50a8c41df51bfda))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#56](https://github.com/meteroid-oss/meteroid-rust/issues/56)) ([85e203c](https://github.com/meteroid-oss/meteroid-rust/commit/85e203c69f9fe89e5f804feaf50a8c41df51bfda))

## [2.4.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.3.0...v2.4.0) (2026-12-17)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#54](https://github.com/meteroid-oss/meteroid-rust/issues/54))
* **api:** `DELETE /api/v2/subscriptions/{id_or_external_id}/schedule/{id}`: api path removed without deprecation
* **api:** `GET /api/v2/subscriptions/{id_or_external_id}/phases`: api path removed without deprecation
* **api:** `GET /api/v2/subscriptions/{id_or_external_id}/schedule`: api path removed without deprecation
* **api:** `POST /api/v2/licenses/{id}/offline`: api path removed without deprecation
* **api:** `POST /api/v2/subscriptions/{id_or_external_id}/phases`: api path removed without deprecation
* **api:** `POST /api/v2/subscriptions/{id_or_external_id}/phases/preview`: api path removed without deprecation

### Features

* **api:** `DELETE /api/v2/subscriptions/{id_or_external_id}/schedule/{id}`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** `GET /api/v2/subscriptions/{id_or_external_id}/phases`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** `GET /api/v2/subscriptions/{id_or_external_id}/schedule`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** `POST /api/v2/licenses/{id}/offline`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** `POST /api/v2/subscriptions/{id_or_external_id}/phases/preview`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** `POST /api/v2/subscriptions/{id_or_external_id}/phases`: api path removed without deprecation ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** add `DELETE /api/v2/subscriptions/{id_or_external_id}/scheduled-changes/{id}`, `GET /api/v2/subscriptions/{id_or_external_id}/scheduled-changes`, `GET /api/v2/subscriptions/{id_or_external_id}/timeline`, `POST /api/v2/licenses/{id}/sign-offline`, `POST /api/v2/subscriptions/{id_or_external_id}/timeline` and 1 more ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#54](https://github.com/meteroid-oss/meteroid-rust/issues/54)) ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))
* **api:** update the API definitions ([3c9bf8c](https://github.com/meteroid-oss/meteroid-rust/commit/3c9bf8c052d52c35ef62d592d6fdcb3aeee052b6))

## [2.3.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.2.0...v2.3.0) (2026-12-13)


### Bug Fixes

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#52](https://github.com/meteroid-oss/meteroid-rust/issues/52)) ([d8fec99](https://github.com/meteroid-oss/meteroid-rust/commit/d8fec998c3f4028ca6af53d8ff5ca522a7fe1071))

## [2.2.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.1.0...v2.2.0) (2026-12-11)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#50](https://github.com/meteroid-oss/meteroid-rust/issues/50))
* **api:** `GET /api/v2/metrics`: removed the required property `data/items/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/metrics/{id_or_code}`: removed the required property `counts_money` from the response with the `200` status
* **api:** `GET /api/v2/pricing-pages/{family}`: removed the required property `cards/items/price/levels/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/webhooks/events`: added `#/components/schemas/InvoiceFinalizeFailedEvent` to the `data/items/` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricArchivedEvent]/data/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricCreatedEvent]/data/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricUpdatedEvent]/data/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/webhooks/events/{id}`: added `#/components/schemas/InvoiceFinalizeFailedEvent` to the response body `oneOf` list for the response status `200`
* **api:** `GET /api/v2/webhooks/events/{id}`: removed the required property `oneOf[#/components/schemas/MetricArchivedEvent]/data/counts_money` from the response with the `200` status
* **api:** `GET /api/v2/webhooks/events/{id}`: removed the required property `oneOf[#/components/schemas/MetricCreatedEvent]/data/counts_money` from the response with the `200` status
* **api:** 8 more breaking changes

### Features

* **api:** `GET /api/v2/metrics/{id_or_code}`: removed the required property `counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/metrics`: removed the required property `data/items/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/pricing-pages/{family}`: removed the required property `cards/items/price/levels/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events/{id}`: added `#/components/schemas/InvoiceFinalizeFailedEvent` to the response body `oneOf` list for the response status `200` ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events/{id}`: removed the required property `oneOf[#/components/schemas/MetricArchivedEvent]/data/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events/{id}`: removed the required property `oneOf[#/components/schemas/MetricCreatedEvent]/data/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events`: added `#/components/schemas/InvoiceFinalizeFailedEvent` to the `data/items/` response property `oneOf` list for the response status `200` ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricArchivedEvent]/data/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricCreatedEvent]/data/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** `GET /api/v2/webhooks/events`: removed the required property `data/items/oneOf[#/components/schemas/MetricUpdatedEvent]/data/counts_money` from the response with the `200` status ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** 8 more breaking changes ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** update `GET /api/v2/credit-notes`, `GET /api/v2/credit-notes/{id}`, `GET /api/v2/invoices`, `GET /api/v2/invoices/{id}`, `GET /api/v2/metrics` and 55 more ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#50](https://github.com/meteroid-oss/meteroid-rust/issues/50)) ([4850dae](https://github.com/meteroid-oss/meteroid-rust/commit/4850daedff69e189b6655ba2c19e03e9a640cca4))

## [2.1.0](https://github.com/meteroid-oss/meteroid-rust/compare/v2.0.0...v2.1.0) (2026-12-11)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#48](https://github.com/meteroid-oss/meteroid-rust/issues/48))
* **api:** `POST webhook:metric.archived`: added the new required request property `data/counts_money`
* **api:** `POST webhook:metric.created`: added the new required request property `data/counts_money`
* **api:** `POST webhook:metric.updated`: added the new required request property `data/counts_money`

### Features

* **api:** `POST webhook:metric.archived`: added the new required request property `data/counts_money` ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))
* **api:** `POST webhook:metric.created`: added the new required request property `data/counts_money` ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))
* **api:** `POST webhook:metric.updated`: added the new required request property `data/counts_money` ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))
* **api:** add `DELETE /api/v2/customers/{id_or_external_id}/payment-methods/{id}` ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))
* **api:** update `DELETE /api/v2/plans/{id_or_code}/draft/term`, `DELETE /api/v2/subscriptions/{id_or_external_id}/schedule/{id}`, `GET /api/v2/coupons`, `GET /api/v2/coupons/{id_or_code}`, `GET /api/v2/metrics` and 112 more ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#48](https://github.com/meteroid-oss/meteroid-rust/issues/48)) ([ccd7bd2](https://github.com/meteroid-oss/meteroid-rust/commit/ccd7bd223f2c80e2c57d29b23e4c222688c916f4))

## [2.0.0](https://github.com/meteroid-oss/meteroid-rust/compare/v1.1.0...v2.0.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#45](https://github.com/meteroid-oss/meteroid-rust/issues/45))
* **api:** `POST webhook:invoice.accounting_pdf_generated`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.closed`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.consolidated`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.created`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.finalized`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.paid`: added the new required request property `data/auto_collection`
* **api:** `POST webhook:invoice.voided`: added the new required request property `data/auto_collection`

### Features

* **api:** `POST webhook:invoice.accounting_pdf_generated`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.closed`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.consolidated`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.created`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.finalized`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.paid`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** `POST webhook:invoice.voided`: added the new required request property `data/auto_collection` ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** add `GET /api/v2/dunning-policy`, `GET /api/v2/tenant`, `PATCH /api/v2/dunning-policy`, `PATCH /api/v2/tenant`, `POST /api/v2/credit-notes/{id}/finalize` and 1 more ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** update `GET /api/v2/credit-notes`, `GET /api/v2/credit-notes/{id}`, `GET /api/v2/invoices`, `GET /api/v2/invoices/{id}`, `GET /api/v2/pricing-pages/{family}` and 58 more ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#45](https://github.com/meteroid-oss/meteroid-rust/issues/45)) ([5f13ac1](https://github.com/meteroid-oss/meteroid-rust/commit/5f13ac199f0e5e73f8848ddb59dd267067b38233))

## [1.1.0](https://github.com/meteroid-oss/meteroid-rust/compare/v1.0.0...v1.1.0) (2026-12-08)


### Features

* **api:** add `DELETE /api/v2/plans/{id_or_code}/entitlements/{id}`, `GET /api/v2/plans/{id_or_code}/entitlements`, `GET /api/v2/plans/{id_or_code}/entitlements/{id}`, `PATCH /api/v2/plans/{id_or_code}/entitlements/{id}`, `POST /api/v2/events/litellm` and 2 more ([cc39a93](https://github.com/meteroid-oss/meteroid-rust/commit/cc39a938a0d45d4275c66f0a157364041ea23eaa))
* **api:** update `GET /api/v2/coupons`, `GET /api/v2/coupons/{id_or_code}`, `GET /api/v2/pricing-pages/{family}`, `GET /api/v2/test_clock`, `GET /api/v2/webhooks/events` and 12 more ([cc39a93](https://github.com/meteroid-oss/meteroid-rust/commit/cc39a938a0d45d4275c66f0a157364041ea23eaa))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#43](https://github.com/meteroid-oss/meteroid-rust/issues/43)) ([cc39a93](https://github.com/meteroid-oss/meteroid-rust/commit/cc39a938a0d45d4275c66f0a157364041ea23eaa))

## [1.0.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.32.0...v1.0.0) (2026-12-07)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#38](https://github.com/meteroid-oss/meteroid-rust/issues/38))
* **api:** `DELETE /api/v1/connected-accounts/{id}`: api path removed without deprecation
* **api:** `DELETE /api/v1/credit-units/{id}/prices/{currency}`: api path removed without deprecation
* **api:** `DELETE /api/v1/custom-property-definitions/{id}`: api path removed without deprecation
* **api:** `DELETE /api/v1/customers/{id_or_alias}`: api path removed without deprecation
* **api:** `DELETE /api/v1/entitlements/{entitlement_id}`: api path removed without deprecation
* **api:** `DELETE /api/v1/oauth-apps/{id}`: api path removed without deprecation
* **api:** `DELETE /api/v1/plans/versions/{plan_version_id}/minimum`: api path removed without deprecation
* **api:** `DELETE /api/v1/webhooks/endpoints/{endpoint_id}`: api path removed without deprecation
* **api:** `GET /api/v1/addons`: api path removed without deprecation
* **api:** `GET /api/v1/addons/{addon_id}`: api path removed without deprecation
* **api:** 90 more breaking changes

### Features

* **api:** `DELETE /api/v1/connected-accounts/{id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/credit-units/{id}/prices/{currency}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/custom-property-definitions/{id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/customers/{id_or_alias}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/entitlements/{entitlement_id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/oauth-apps/{id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/plans/versions/{plan_version_id}/minimum`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `DELETE /api/v1/webhooks/endpoints/{endpoint_id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `GET /api/v1/addons/{addon_id}`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** `GET /api/v1/addons`: api path removed without deprecation ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** 90 more breaking changes ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** update SDKs to Meteroid API v2 2026-12-04 ([#38](https://github.com/meteroid-oss/meteroid-rust/issues/38)) ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))
* **api:** update the API definitions ([cc75fa2](https://github.com/meteroid-oss/meteroid-rust/commit/cc75fa2edc00848d28ebac28d22ef56077d22d48))

## [0.32.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.8...v0.32.0) (2026-12-03)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to meteroid 0.1.0 ([#35](https://github.com/meteroid-oss/meteroid-rust/issues/35))
* **api:** `GET /api/v1/addons`: added `#/components/schemas/ResetPeriod, subschema #2` to the `data/items/entitlements/items/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/addons/{addon_id}`: added `#/components/schemas/ResetPeriod, subschema #2` to the `entitlements/items/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/customers/{id_or_alias}/budgets`: api path removed without deprecation
* **api:** `GET /api/v1/customers/{id_or_alias}/entitlements`: added `#/components/schemas/AppCountedEffectiveEntitlementValue, #/components/schemas/CreditBalanceEffectiveEntitlementValue, #/components/schemas/NotEntitledEffectiveEntitlementValue` to the `data/items/value` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/entitlements/{entitlement_id}`: added `#/components/schemas/ResetPeriod, subschema #2` to the `value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/features`: the response property `data/items/feature_type` became optional for the status `200`
* **api:** `GET /api/v1/features`: added `#/components/schemas/FeatureType, subschema #2` to the `data/items/feature_type` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/features`: added `#/components/schemas/ResetPeriod, subschema #2` to the `data/items/entitlement/oneOf[#/components/schemas/Entitlement]/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/features/{id_or_code}`: the response property `feature_type` became optional for the status `200`
* **api:** `GET /api/v1/features/{id_or_code}`: added `#/components/schemas/FeatureType, subschema #2` to the `feature_type` response property `oneOf` list for the response status `200`
* **api:** 54 more breaking changes

### Features

* **api:** `GET /api/v1/addons/{addon_id}`: added `#/components/schemas/ResetPeriod, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `entitlements/items/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/addons`: added `#/components/schemas/ResetPeriod, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `data/items/entitlements/items/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/customers/{id_or_alias}/budgets`: api path removed without deprecation ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/customers/{id_or_alias}/entitlements`: added `#/components/schemas/AppCountedEffectiveEntitlementValue, #/components/schemas/CreditBalanceEffectiveEntitlementValue, #/components/schemas/NotEntitledEffectiveEntitlementValue` to the `data/items/value` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/entitlements/{entitlement_id}`: added `#/components/schemas/ResetPeriod, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/features/{id_or_code}`: added `#/components/schemas/FeatureType, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `feature_type` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/features/{id_or_code}`: the response property `feature_type` became optional for the status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/features`: added `#/components/schemas/FeatureType, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `data/items/feature_type` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/features`: added `#/components/schemas/ResetPeriod, subschema [#2](https://github.com/meteroid-oss/meteroid-rust/issues/2)` to the `data/items/entitlement/oneOf[#/components/schemas/Entitlement]/value/oneOf[#/components/schemas/MeteredEntitlementValue]/reset_period` response property `oneOf` list for the response status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** `GET /api/v1/features`: the response property `data/items/feature_type` became optional for the status `200` ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** 54 more breaking changes ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** update `DELETE /api/v1/connected-accounts/{id}` and 6967 more ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))
* **api:** update SDKs to meteroid 0.1.0 ([#35](https://github.com/meteroid-oss/meteroid-rust/issues/35)) ([9422d72](https://github.com/meteroid-oss/meteroid-rust/commit/9422d7243edb638ee321e543f055876100ba9f82))

## [0.31.8](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.7...v0.31.8) (2026-11-25)


### Features

* **api:** update `GET /api/v1/licenses`, `GET /api/v1/licenses/{license_id}`, `POST /api/v1/licenses`, `POST /api/v1/licenses/{license_id}/revoke` ([3c36e9f](https://github.com/meteroid-oss/meteroid-rust/commit/3c36e9fab4ce2801282bc70053ce661453c3c890))
* **api:** update SDKs to meteroid 0.1.0 ([#32](https://github.com/meteroid-oss/meteroid-rust/issues/32)) ([3c36e9f](https://github.com/meteroid-oss/meteroid-rust/commit/3c36e9fab4ce2801282bc70053ce661453c3c890))

## [0.31.7](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.6...v0.31.7) (2026-11-23)


### Features

* **api:** add `POST /api/v1/events/{event_id}/amend`, `POST /api/v1/events/{event_id}/void` ([225d413](https://github.com/meteroid-oss/meteroid-rust/commit/225d4137b2798dc0c630d2c7dc43a4fa1a52478f))
* **api:** update `GET /api/v1/invoices`, `GET /api/v1/invoices/{invoice_id}`, `PATCH /api/v1/invoices/{invoice_id}/custom-properties`, `POST /api/v1/invoices/{invoice_id}/refresh` ([225d413](https://github.com/meteroid-oss/meteroid-rust/commit/225d4137b2798dc0c630d2c7dc43a4fa1a52478f))
* **api:** update SDKs to meteroid 0.1.0 ([#30](https://github.com/meteroid-oss/meteroid-rust/issues/30)) ([225d413](https://github.com/meteroid-oss/meteroid-rust/commit/225d4137b2798dc0c630d2c7dc43a4fa1a52478f))

## [0.31.6](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.5...v0.31.6) (2026-11-22)


### Features

* **api:** update `GET /api/v1/subscriptions/{subscription_id}`, `PATCH /api/v1/subscriptions/{subscription_id}`, `POST /api/v1/subscriptions`, `POST /api/v1/subscriptions/{subscription_id}/cancel` ([4535f6c](https://github.com/meteroid-oss/meteroid-rust/commit/4535f6ca91ae3ddcda0cbbec13d050e3c8d72948))
* **api:** update SDKs to meteroid 0.1.0 ([#28](https://github.com/meteroid-oss/meteroid-rust/issues/28)) ([4535f6c](https://github.com/meteroid-oss/meteroid-rust/commit/4535f6ca91ae3ddcda0cbbec13d050e3c8d72948))

## [0.31.5](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.4...v0.31.5) (2026-11-22)


### Features

* **api:** add `POST /api/v1/invoices/{invoice_id}/mark-paid`, `POST /api/v1/invoices/{invoice_id}/mark-uncollectible`, `POST /api/v1/invoices/{invoice_id}/payments`, `POST /api/v1/invoices/{invoice_id}/payments/{transaction_id}/reverse` ([521f702](https://github.com/meteroid-oss/meteroid-rust/commit/521f702abf99364affbb7abae2501015c415475a))
* **api:** update `GET /api/v1/credit-notes`, `GET /api/v1/credit-notes/{credit_note_id}`, `GET /api/v1/invoices`, `GET /api/v1/invoices/{invoice_id}`, `GET /api/v1/metrics/{metric_id}` and 11 more ([521f702](https://github.com/meteroid-oss/meteroid-rust/commit/521f702abf99364affbb7abae2501015c415475a))
* **api:** update SDKs to meteroid 0.1.0 ([#26](https://github.com/meteroid-oss/meteroid-rust/issues/26)) ([521f702](https://github.com/meteroid-oss/meteroid-rust/commit/521f702abf99364affbb7abae2501015c415475a))

## [0.31.4](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.3...v0.31.4) (2026-11-13)


### Features

* **api:** update `GET /api/v1/licenses`, `GET /api/v1/licenses/{license_id}`, `POST /api/v1/licenses`, `POST /api/v1/licenses/{license_id}/revoke` ([3de55b4](https://github.com/meteroid-oss/meteroid-rust/commit/3de55b438f9cb84b3ad4ad4a19a4417f5c97f234))
* **api:** update SDKs to meteroid 0.1.0 ([#24](https://github.com/meteroid-oss/meteroid-rust/issues/24)) ([3de55b4](https://github.com/meteroid-oss/meteroid-rust/commit/3de55b438f9cb84b3ad4ad4a19a4417f5c97f234))

## [0.31.3](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.2...v0.31.3) (2026-11-06)


### Features

* **api:** update `GET /api/v1/usage/customer/{customer_id}/costs`, `GET /api/v1/usage/customer/{customer_id}/events`, `GET /api/v1/usage/subscription/{subscription_id}/costs`, `GET /api/v1/usage/subscription/{subscription_id}/events`, `POST webhook:payment.failed` and 5 more ([0ba8273](https://github.com/meteroid-oss/meteroid-rust/commit/0ba82731d0b9a2dc55b3f8071b132c897629ff2a))
* **api:** update SDKs to meteroid 0.1.0 ([#22](https://github.com/meteroid-oss/meteroid-rust/issues/22)) ([0ba8273](https://github.com/meteroid-oss/meteroid-rust/commit/0ba82731d0b9a2dc55b3f8071b132c897629ff2a))

## [0.31.2](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.1...v0.31.2) (2026-11-05)


### Features

* **api:** update `PATCH /api/v1/customers/{id_or_alias}/budgets/{budget_id}`, `PATCH /api/v1/customers/{id_or_alias}/wallets/{currency}`, `POST /api/v1/customers/{id_or_alias}/budgets`, `PUT /api/v1/plans/versions/{plan_version_id}/minimum`, `PUT /api/v1/plans/{plan_id}` ([709f687](https://github.com/meteroid-oss/meteroid-rust/commit/709f68780964629014b67ed1fe09f76348f64727))
* **api:** update SDKs to meteroid 0.1.0 ([#20](https://github.com/meteroid-oss/meteroid-rust/issues/20)) ([709f687](https://github.com/meteroid-oss/meteroid-rust/commit/709f68780964629014b67ed1fe09f76348f64727))

## [0.31.1](https://github.com/meteroid-oss/meteroid-rust/compare/v0.31.0...v0.31.1) (2026-10-30)


### Features

* **api:** add `GET /api/v1/licenses`, `GET /api/v1/licenses/{license_id}`, `GET /api/v1/licenses/{license_id}/activation-code`, `GET /api/v1/licensing/signing-keys`, `POST /api/v1/licenses` and 2 more ([7b390a7](https://github.com/meteroid-oss/meteroid-rust/commit/7b390a7ade0826d453c58e206336ef482599d451))
* **api:** update `GET /api/v1/plans`, `GET /api/v1/plans/{plan_id}`, `PATCH /api/v1/plans/{plan_id}`, `POST /api/v1/custom-property-definitions`, `POST /api/v1/plans` and 3 more ([7b390a7](https://github.com/meteroid-oss/meteroid-rust/commit/7b390a7ade0826d453c58e206336ef482599d451))
* **api:** update SDKs to meteroid 0.1.0 ([#18](https://github.com/meteroid-oss/meteroid-rust/issues/18)) ([7b390a7](https://github.com/meteroid-oss/meteroid-rust/commit/7b390a7ade0826d453c58e206336ef482599d451))

## [0.31.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.30.1...v0.31.0) (2026-10-28)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to meteroid 0.1.0 ([#16](https://github.com/meteroid-oss/meteroid-rust/issues/16))
* **api:** `GET /api/v1/coupons`: added `#/components/schemas/CreditDiscount` to the `data/items/discount` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/coupons/{coupon_id}`: added `#/components/schemas/CreditDiscount` to the `discount` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/plans`: added `#/components/schemas/CreditPlanFee` to the `data/items/price_components/items/fee/oneOf[#/components/schemas/Fee]/` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/plans/{plan_id}`: added `#/components/schemas/CreditPlanFee` to the `price_components/items/fee/oneOf[#/components/schemas/Fee]/` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/products`: added `#/components/schemas/CreditFeeStructure` to the `data/items/fee_structure` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/products/{product_id}`: added `#/components/schemas/CreditFeeStructure` to the `fee_structure` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditDiscount` to the `applied_coupons/items/coupon/discount` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditFee` to the `add_ons/items/fee` response property `oneOf` list for the response status `200`
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditFee` to the `components/items/fee` response property `oneOf` list for the response status `200`
* **api:** `PATCH /api/v1/coupons/{coupon_id}`: added the new required request property `discount/oneOf[#/components/schemas/CouponDiscount]/oneOf[#/components/schemas/FixedDiscount]/type`
* **api:** 90 more breaking changes

### Features

* **api:** `GET /api/v1/coupons/{coupon_id}`: added `#/components/schemas/CreditDiscount` to the `discount` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/coupons`: added `#/components/schemas/CreditDiscount` to the `data/items/discount` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/plans/{plan_id}`: added `#/components/schemas/CreditPlanFee` to the `price_components/items/fee/oneOf[#/components/schemas/Fee]/` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/plans`: added `#/components/schemas/CreditPlanFee` to the `data/items/price_components/items/fee/oneOf[#/components/schemas/Fee]/` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/products/{product_id}`: added `#/components/schemas/CreditFeeStructure` to the `fee_structure` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/products`: added `#/components/schemas/CreditFeeStructure` to the `data/items/fee_structure` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditDiscount` to the `applied_coupons/items/coupon/discount` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditFee` to the `add_ons/items/fee` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `GET /api/v1/subscriptions/{subscription_id}`: added `#/components/schemas/CreditFee` to the `components/items/fee` response property `oneOf` list for the response status `200` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** `PATCH /api/v1/coupons/{coupon_id}`: added the new required request property `discount/oneOf[#/components/schemas/CouponDiscount]/oneOf[#/components/schemas/FixedDiscount]/type` ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** 90 more breaking changes ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** update SDKs to meteroid 0.1.0 ([#16](https://github.com/meteroid-oss/meteroid-rust/issues/16)) ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))
* **api:** update the API definitions ([f385efa](https://github.com/meteroid-oss/meteroid-rust/commit/f385efa4270f0a72b6a55ce3aaef7e982e1a12bb))

## [0.30.1](https://github.com/meteroid-oss/meteroid-rust/compare/v0.30.0...v0.30.1) (2026-10-16)


### Bug Fixes

* **api:** update SDKs to meteroid 0.1.0 ([#14](https://github.com/meteroid-oss/meteroid-rust/issues/14)) ([ce050e1](https://github.com/meteroid-oss/meteroid-rust/commit/ce050e16f2b106b56a8ebefd3d59719cd5d36493))

## [0.30.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.29.0...v0.30.0) (2026-10-09)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to meteroid 0.1.0 ([#12](https://github.com/meteroid-oss/meteroid-rust/issues/12))
* **api:** `POST /api/v1/events/ingest`: the `events/items/timestamp` request property `type/format` changed from `string` to `string, null/date-time`

### Features

* **api:** `POST /api/v1/events/ingest`: the `events/items/timestamp` request property `type/format` changed from `string` to `string, null/date-time` ([b5fb703](https://github.com/meteroid-oss/meteroid-rust/commit/b5fb7039dbec3285355854b7d5b8cb8e15eb520a))
* **api:** add `DELETE /api/v1/webhooks/endpoints/{endpoint_id}` ([b5fb703](https://github.com/meteroid-oss/meteroid-rust/commit/b5fb7039dbec3285355854b7d5b8cb8e15eb520a))
* **api:** update `GET /api/v1/plans` and 1029 more ([b5fb703](https://github.com/meteroid-oss/meteroid-rust/commit/b5fb7039dbec3285355854b7d5b8cb8e15eb520a))
* **api:** update SDKs to meteroid 0.1.0 ([#12](https://github.com/meteroid-oss/meteroid-rust/issues/12)) ([b5fb703](https://github.com/meteroid-oss/meteroid-rust/commit/b5fb7039dbec3285355854b7d5b8cb8e15eb520a))

## [0.29.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.28.0...v0.29.0) (2026-10-08)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to meteroid 0.1.0 ([#10](https://github.com/meteroid-oss/meteroid-rust/issues/10))

### Features

* **api:** update SDKs to meteroid 0.1.0 ([#10](https://github.com/meteroid-oss/meteroid-rust/issues/10)) ([0aeaec1](https://github.com/meteroid-oss/meteroid-rust/commit/0aeaec1333c19f165bf843207a2cd1fd8b6b03ac))

## [0.28.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.27.1...v0.28.0) (2026-10-07)


### ⚠ BREAKING CHANGES

* **api:** update SDKs to meteroid 0.1.0 ([#8](https://github.com/meteroid-oss/meteroid-rust/issues/8))

### Features

* **api:** update SDKs to meteroid 0.1.0 ([#8](https://github.com/meteroid-oss/meteroid-rust/issues/8)) ([d0a7f3d](https://github.com/meteroid-oss/meteroid-rust/commit/d0a7f3db998e1ffe7be043a35242deec6d0de0f7))

## [0.27.1](https://github.com/meteroid-oss/meteroid-rust/compare/v0.27.0...v0.27.1) (2026-10-06)


### Features

* enable the webhook verifier by default ([#4](https://github.com/meteroid-oss/meteroid-rust/issues/4)) ([dc965ad](https://github.com/meteroid-oss/meteroid-rust/commit/dc965ad09ae870b6a1e3f15c7fbd4f17ad8b5969))

## [0.27.0](https://github.com/meteroid-oss/meteroid-rust/compare/v0.1.0...v0.27.0) (2026-10-06)


### Features

* **api:** update SDKs to meteroid 0.1.0 ([#1](https://github.com/meteroid-oss/meteroid-rust/issues/1)) ([8fbaa43](https://github.com/meteroid-oss/meteroid-rust/commit/8fbaa43eca7f8adf3055f041984ca8643ec6189b))


### Bug Fixes

* **api:** update SDKs to meteroid 0.1.0 ([#3](https://github.com/meteroid-oss/meteroid-rust/issues/3)) ([3dd18f6](https://github.com/meteroid-oss/meteroid-rust/commit/3dd18f61d9d7edb6dbc71324cd3d7d03e85b3f5b))
