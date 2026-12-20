// this file is @generated
//! The [`Meteroid`] client, its resources and what their calls take and return.
#[path = "../binary_response.rs"]
mod binary_response;
#[path = "../call.rs"]
mod call;
pub mod client;
#[path = "../event_stream.rs"]
mod event_stream;
#[path = "../middleware.rs"]
pub mod middleware;
#[path = "../upload.rs"]
pub mod upload;
pub use crate::connector::{http_client, HttpClient};
pub use binary_response::BinaryResponse;
pub use call::{ApiResponse, Call};
pub use event_stream::{EventStream, SseEvent};
pub use upload::{RequestBody, Upload};
#[path = "../auth_schemes.rs"]
pub(crate) mod auth_schemes;
pub use auth_schemes::{BasicAuth, TokenProvider};
#[path = "../pagination.rs"]
pub(crate) mod pagination;
pub use pagination::{Page, PageCall, Pages, Paginator};
#[path = "../request_options.rs"]
mod request_options;
pub use request_options::RequestOptions;

/// The `http` crate, whose `HeaderMap`, `StatusCode` and `Method` the API uses.
pub use ::http;
pub use bytes::Bytes;

/// The error body nearly every operation documents.
pub type ErrorBody = crate::models::Problem;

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
mod invoices_payments;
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
mod usage_costs_api;
mod usage_events;
mod webhooks;
mod webhooks_deliveries;
mod webhooks_endpoints;
mod webhooks_events;

pub use self::{
    add_ons::{
        AddOns, AddOnsArchiveOptions, AddOnsCreateOptions, AddOnsListOptions,
        AddOnsUnarchiveOptions,
    },
    adoption::{Adoption, AdoptionListAccountsOptions, AdoptionReportMilestoneOptions},
    ai::{Ai, AiExportTracesOptions, AiIngestLitellmLogsOptions},
    cancellation_flow::{
        CancellationFlow, CancellationFlowAcceptOfferOptions, CancellationFlowConfirmOptions,
        CancellationFlowStartOptions, CancellationFlowSubmitReasonOptions,
    },
    cancellation_flow_retention_offers::{
        CancellationFlowRetentionOffers, CancellationFlowRetentionOffersArchiveOptions,
        CancellationFlowRetentionOffersCreateOptions, CancellationFlowRetentionOffersListOptions,
    },
    cancellation_flow_retention_reasons::{
        CancellationFlowRetentionReasons, CancellationFlowRetentionReasonsArchiveOptions,
        CancellationFlowRetentionReasonsCreateOptions, CancellationFlowRetentionReasonsListOptions,
        CancellationFlowRetentionReasonsReorderOptions,
    },
    checkout_sessions::{
        CheckoutSessions, CheckoutSessionsCancelOptions, CheckoutSessionsCompleteOptions,
        CheckoutSessionsCreateOptions, CheckoutSessionsListOptions,
    },
    client::{Meteroid, MeteroidBuilder},
    connected_accounts::{
        ConnectedAccounts, ConnectedAccountsCreateOnboardingLinkOptions,
        ConnectedAccountsCreateOptions, ConnectedAccountsListOptions,
    },
    coupons::{
        Coupons, CouponsArchiveOptions, CouponsCreateOptions, CouponsDisableOptions,
        CouponsEnableOptions, CouponsListOptions, CouponsUnarchiveOptions,
    },
    credit_notes::{
        CreditNotes, CreditNotesCreateOptions, CreditNotesFinalizeOptions, CreditNotesListOptions,
        CreditNotesVoidOptions,
    },
    credit_units::{
        CreditUnits, CreditUnitsArchiveOptions, CreditUnitsCreateOptions, CreditUnitsListOptions,
        CreditUnitsUnarchiveOptions,
    },
    credits::{Credits, CreditsCreateTopUpOptions, CreditsListLedgerOptions},
    credits_grants::{CreditsGrants, CreditsGrantsCreateOptions, CreditsGrantsListOptions},
    credits_wallets::{CreditsWallets, CreditsWalletsCheckOptions},
    custom_property_definitions::{
        CustomPropertyDefinitions, CustomPropertyDefinitionsArchiveOptions,
        CustomPropertyDefinitionsCreateOptions, CustomPropertyDefinitionsListOptions,
        CustomPropertyDefinitionsUnarchiveOptions,
    },
    customers::{
        Customers, CustomersArchiveOptions, CustomersCreateOptions,
        CustomersCreatePaymentMethodSetupOptions, CustomersCreatePortalTokenOptions,
        CustomersListOptions, CustomersUnarchiveOptions,
    },
    customers_payment_methods::{CustomersPaymentMethods, CustomersPaymentMethodsListOptions},
    entitlements::{
        Entitlements, EntitlementsCheckByQueryOptions, EntitlementsListForCustomerOptions,
        EntitlementsListHistoryOptions, EntitlementsReportUsageOptions,
        EntitlementsRetrieveForCustomerOptions,
    },
    entitlements_overrides::{
        EntitlementsOverrides, EntitlementsOverridesCreateOptions, EntitlementsOverridesListOptions,
    },
    events::{
        Events, EventsAmendOptions, EventsIngestOptions, EventsIngestSegmentOptions,
        EventsVoidOptions,
    },
    feature_requests::{
        FeatureRequests, FeatureRequestsAcceptOptions, FeatureRequestsCreateOptions,
        FeatureRequestsDeclineOptions, FeatureRequestsListOptions,
    },
    features::{
        Features, FeaturesArchiveOptions, FeaturesCreateOptions, FeaturesDisableOptions,
        FeaturesEnableOptions, FeaturesListOptions, FeaturesUnarchiveOptions,
    },
    invoices::{
        Invoices, InvoicesCreateOptions, InvoicesFinalizeOptions, InvoicesListOptions,
        InvoicesMarkPaidOptions, InvoicesMarkUncollectibleOptions, InvoicesRefreshOptions,
        InvoicesVoidOptions,
    },
    invoices_payments::{
        InvoicesPayments, InvoicesPaymentsCreateOptions, InvoicesPaymentsReverseOptions,
    },
    invoicing_entities::{InvoicingEntities, InvoicingEntitiesListOptions},
    licenses::{
        Licenses, LicensesCreateOptions, LicensesListOptions, LicensesRevokeOptions,
        LicensesSignOfflineOptions,
    },
    managed_quantities::{
        ManagedQuantities, ManagedQuantitiesArchiveOptions, ManagedQuantitiesCreateOptions,
        ManagedQuantitiesListOptions, ManagedQuantitiesUnarchiveOptions,
    },
    me::Me,
    metrics::{
        Metrics, MetricsArchiveOptions, MetricsCreateOptions, MetricsListOptions,
        MetricsUnarchiveOptions,
    },
    oauth_apps::{
        OauthApps, OauthAppsCreateOptions, OauthAppsListOptions, OauthAppsRotateSecretOptions,
    },
    offers::{
        Offers, OffersArchiveOptions, OffersCreateOptions, OffersListOptions,
        OffersUnarchiveOptions,
    },
    plans::{
        Plans, PlansArchiveOptions, PlansCreateOptions, PlansListOptions, PlansListVersionsOptions,
        PlansRetrieveOptions, PlansUnarchiveOptions,
    },
    plans_draft::{PlansDraft, PlansDraftPublishOptions},
    plans_entitlements::{
        PlansEntitlements, PlansEntitlementsCreateOptions, PlansEntitlementsListOptions,
    },
    pricing_pages::{PricingPages, PricingPagesRetrieveOptions},
    product_families::{
        ProductFamilies, ProductFamiliesArchiveOptions, ProductFamiliesCreateOptions,
        ProductFamiliesListOptions, ProductFamiliesUnarchiveOptions,
    },
    products::{
        Products, ProductsArchiveOptions, ProductsCreateOptions, ProductsListOptions,
        ProductsUnarchiveOptions,
    },
    quotes::{
        Quotes, QuotesAcceptOptions, QuotesCancelOptions, QuotesConvertOptions,
        QuotesCreateOptions, QuotesDuplicateOptions, QuotesListOptions, QuotesSendOptions,
    },
    rate_cards::{
        RateCards, RateCardsArchiveOptions, RateCardsCreateOptions, RateCardsListChangesOptions,
        RateCardsListOptions, RateCardsRetrieveOptions, RateCardsUnarchiveOptions,
        RateCardsUpdateRatesOptions,
    },
    resource_types::{
        ResourceTypes, ResourceTypesArchiveOptions, ResourceTypesCreateOptions,
        ResourceTypesListOptions, ResourceTypesUnarchiveOptions,
    },
    resources::{
        Resources, ResourcesArchiveOptions, ResourcesListOptions, ResourcesUnarchiveOptions,
    },
    rollouts::{
        Rollouts, RolloutsCancelOptions, RolloutsCreateOptions, RolloutsListOptions,
        RolloutsListSubscriptionsOptions, RolloutsScheduleOptions,
    },
    spend_limits::{
        SpendLimits, SpendLimitsArchiveOptions, SpendLimitsCreateOptions, SpendLimitsListOptions,
        SpendLimitsUnarchiveOptions,
    },
    subscriptions::{
        Subscriptions, SubscriptionsActivateOptions, SubscriptionsApplyOfferOptions,
        SubscriptionsCancelOptions, SubscriptionsCreateOptions, SubscriptionsEndGrantOptions,
        SubscriptionsListOptions, SubscriptionsRevokeCancellationOptions,
    },
    subscriptions_amendments::{SubscriptionsAmendments, SubscriptionsAmendmentsCreateOptions},
    subscriptions_coupons::{
        SubscriptionsCoupons, SubscriptionsCouponsEndOptions, SubscriptionsCouponsRedeemOptions,
    },
    subscriptions_end_term_early::{
        SubscriptionsEndTermEarly, SubscriptionsEndTermEarlyCreateOptions,
    },
    subscriptions_levels::{SubscriptionsLevels, SubscriptionsLevelsUpdateOptions},
    subscriptions_plan_change::{SubscriptionsPlanChange, SubscriptionsPlanChangeCreateOptions},
    subscriptions_quantities::{SubscriptionsQuantities, SubscriptionsQuantitiesUpdateOptions},
    subscriptions_scheduled_changes::SubscriptionsScheduledChanges,
    subscriptions_timeline::{
        SubscriptionsTimeline, SubscriptionsTimelineEditOptions,
        SubscriptionsTimelineRetrieveOptions,
    },
    subscriptions_trial::{
        SubscriptionsTrial, SubscriptionsTrialEndOptions, SubscriptionsTrialExtendOptions,
    },
    tenant_api::TenantApi,
    usage::{
        Usage, UsageRetrieveForCustomerOptions, UsageRetrieveForSubscriptionOptions,
        UsageRetrieveSummaryOptions, UsageRetrieveUnattributedOptions,
    },
    usage_costs_api::{
        UsageCostsApi, UsageCostsApiListForCustomerOptions, UsageCostsApiListForSubscriptionOptions,
    },
    usage_events::{
        UsageEvents, UsageEventsListForCustomerOptions, UsageEventsListForSubscriptionOptions,
    },
    webhooks::Webhooks,
    webhooks_deliveries::{WebhooksDeliveries, WebhooksDeliveriesResendOptions},
    webhooks_endpoints::{
        WebhooksEndpoints, WebhooksEndpointsArchiveOptions, WebhooksEndpointsCreateOptions,
        WebhooksEndpointsListDeliveriesOptions, WebhooksEndpointsListOptions,
        WebhooksEndpointsRotateSecretOptions, WebhooksEndpointsTestOptions,
    },
    webhooks_events::{WebhooksEvents, WebhooksEventsListOptions},
};

/// Typed accessors of the paging fields of each paginated operation's response.
pub(crate) mod pages {
    use super::pagination::Fields;
    use crate::models;
    pub(crate) static ADD_ONS_LIST: Fields<models::AddOnList, models::AddOn> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static ADOPTION_LIST_ACCOUNTS: Fields<
        models::AdoptionAccountList,
        models::AdoptionAccount,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CHECKOUT_SESSIONS_LIST: Fields<
        models::CheckoutSessionList,
        models::CheckoutSession,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CONNECTED_ACCOUNTS_LIST: Fields<
        models::ConnectedAccountList,
        models::ConnectedAccount,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static COUPONS_LIST: Fields<models::CouponList, models::Coupon> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CREDIT_NOTES_LIST: Fields<models::CreditNoteList, models::CreditNote> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
    pub(crate) static CREDIT_UNITS_LIST: Fields<models::CreditUnitList, models::CreditUnit> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
    pub(crate) static CREDITS_LIST_LEDGER: Fields<models::LedgerEntryList, models::LedgerEntry> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
    pub(crate) static CREDITS_GRANTS_LIST: Fields<
        models::CustomerCreditGrantList,
        models::CustomerCreditGrant,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CUSTOM_PROPERTY_DEFINITIONS_LIST: Fields<
        models::CustomPropertyDefinitionList,
        models::CustomPropertyDefinition,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CUSTOMERS_LIST: Fields<models::CustomerList, models::Customer> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static CUSTOMERS_PAYMENT_METHODS_LIST: Fields<
        models::PaymentMethodList,
        models::PaymentMethod,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static ENTITLEMENTS_LIST_HISTORY: Fields<
        models::EntitlementHistory,
        models::Entitlement,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static ENTITLEMENTS_OVERRIDES_LIST: Fields<
        models::EntitlementOverrideList,
        models::Entitlement,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static FEATURE_REQUESTS_LIST: Fields<
        models::FeatureRequestList,
        models::FeatureRequest,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static FEATURES_LIST: Fields<models::FeatureList, models::Feature> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static INVOICES_LIST: Fields<models::InvoiceList, models::Invoice> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static INVOICING_ENTITIES_LIST: Fields<
        models::InvoicingEntityList,
        models::InvoicingEntity,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static LICENSES_LIST: Fields<models::LicenseList, models::License> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static MANAGED_QUANTITIES_LIST: Fields<
        models::ManagedQuantityList,
        models::ManagedQuantity,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static METRICS_LIST: Fields<models::MetricList, models::Metric> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static OAUTH_APPS_LIST: Fields<models::OAuthAppList, models::OAuthApp> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static OFFERS_LIST: Fields<models::OfferList, models::Offer> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static PLANS_LIST: Fields<models::PlanList, models::Plan> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static PLANS_LIST_VERSIONS: Fields<
        models::PlanVersionList,
        models::PlanVersionSummary,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static PLANS_ENTITLEMENTS_LIST: Fields<
        models::PlanEntitlementList,
        models::Entitlement,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static PRODUCT_FAMILIES_LIST: Fields<
        models::ProductFamilyList,
        models::ProductFamily,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static PRODUCTS_LIST: Fields<models::ProductList, models::Product> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static QUOTES_LIST: Fields<models::QuoteList, models::Quote> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static RATE_CARDS_LIST: Fields<models::RateCardList, models::RateCardSummary> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
    pub(crate) static RATE_CARDS_LIST_CHANGES: Fields<
        models::RateCardChangeList,
        models::RateCardChange,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static RESOURCES_LIST: Fields<models::ResourceList, models::Resource> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static ROLLOUTS_LIST: Fields<models::RolloutList, models::Rollout> = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static ROLLOUTS_LIST_SUBSCRIPTIONS: Fields<
        models::RolloutSubscriptionList,
        models::RolloutSubscription,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static SPEND_LIMITS_LIST: Fields<models::SpendLimitList, models::SpendLimit> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
    pub(crate) static SUBSCRIPTIONS_LIST: Fields<
        models::SubscriptionList,
        models::SubscriptionSummary,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static USAGE_EVENTS_LIST_FOR_CUSTOMER: Fields<
        models::UsageEventList,
        models::UsageEvent,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static USAGE_EVENTS_LIST_FOR_SUBSCRIPTION: Fields<
        models::UsageEventList,
        models::UsageEvent,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static WEBHOOKS_ENDPOINTS_LIST: Fields<
        models::WebhookEndpointList,
        models::WebhookEndpoint,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static WEBHOOKS_ENDPOINTS_LIST_DELIVERIES: Fields<
        models::WebhookDeliveryList,
        models::WebhookDelivery,
    > = Fields {
        items: |page| Some(&page.data),
        items_mut: |page| Some(&mut page.data),
        next_cursor: Some(|page| page.next_cursor.as_deref()),
        item_cursor: None,
        has_more: Some(|page| Some(page.has_more)),
        total: None,
    };
    pub(crate) static WEBHOOKS_EVENTS_LIST: Fields<models::WebhookEventList, models::WebhookEvent> =
        Fields {
            items: |page| Some(&page.data),
            items_mut: |page| Some(&mut page.data),
            next_cursor: Some(|page| page.next_cursor.as_deref()),
            item_cursor: None,
            has_more: Some(|page| Some(page.has_more)),
            total: None,
        };
}
