// this file is @generated
//! The schemas of the API. Structs keep the properties they do not declare in `extra`.
#![allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::default_trait_access,
    clippy::doc_markdown
)]

#[path = "../codec.rs"]
pub(crate) mod codec;
#[path = "../unions.rs"]
pub(crate) mod union_rules;

pub mod actor;
pub mod actor_type;
pub mod add_on;
pub mod add_on_event;
pub mod add_on_event_data;
pub mod add_on_id;
pub mod add_on_list_response;
pub mod address;
pub mod alert_id;
pub mod alert_triggered_event_data;
pub mod alert_triggered_webhook_event;
pub mod all_components_scope;
pub mod amend_event_request;
pub mod app_count_explain;
pub mod app_counted_effective_entitlement_value;
pub mod applied_coupon;
pub mod applied_coupon_detailed;
pub mod applied_coupon_id;
pub mod attributed_to;
pub mod attributed_to_customer_variant;
pub mod attributed_to_type_variant;
pub mod auto_top_up;
pub mod auto_top_up_cap_reached_event;
pub mod auto_top_up_cap_reached_event_data;
pub mod auto_top_up_consent_changed_event;
pub mod auto_top_up_consent_changed_event_data;
pub mod auto_top_up_event;
pub mod auto_top_up_event_data;
pub mod auto_top_up_method;
pub mod auto_top_up_status;
pub mod auto_top_up_write_request;
pub mod available_parameters;
pub mod bank_account_id;
pub mod bank_transfer_payment_method_config;
pub mod batch_job_chunk_id;
pub mod batch_job_detail_response;
pub mod batch_job_failures_response;
pub mod batch_job_id;
pub mod batch_job_item_failure_response;
pub mod batch_job_list_response;
pub mod batch_job_response;
pub mod batch_job_status;
pub mod batch_job_type;
pub mod billable_metric_id;
pub mod billing_config;
pub mod billing_cycle_reset_period;
pub mod billing_metric_aggregate_enum;
pub mod billing_period_enum;
pub mod billing_type;
pub mod billing_type_enum;
pub mod boolean_config_value;
pub mod boolean_effective_entitlement_value;
pub mod boolean_entitlement_value;
pub mod boolean_feature_type;
pub mod boolean_resolved_entitlement_value;
pub mod calendar_reset_period;
pub mod calendar_unit;
pub mod cancel_checkout_session_response;
pub mod cancel_subscription_request;
pub mod cancel_subscription_response;
pub mod capacity_fee;
pub mod capacity_fee_structure;
pub mod capacity_plan_fee;
pub mod capacity_pricing;
pub mod capacity_threshold;
pub mod checkout_payment_kept_as_credit_event;
pub mod checkout_payment_kept_as_credit_event_data;
pub mod checkout_session;
pub mod checkout_session_id;
pub mod checkout_session_status;
pub mod checkout_type;
pub mod component_override;
pub mod component_parameterization;
pub mod component_parameters;
pub mod components_scope;
pub mod config_effective_entitlement_value;
pub mod config_entitlement_value;
pub mod config_feature_type;
pub mod config_resolved_entitlement_value;
pub mod config_value;
pub mod config_value_type;
pub mod connected_account;
pub mod connected_account_id;
pub mod connected_accounts_response;
pub mod connection_status;
pub mod connection_type;
pub mod country_code;
pub mod coupon;
pub mod coupon_credit_scope;
pub mod coupon_discount;
pub mod coupon_event;
pub mod coupon_event_data;
pub mod coupon_filter;
pub mod coupon_id;
pub mod coupon_line_item;
pub mod coupon_list_response;
pub mod create_add_on_request;
pub mod create_checkout_session_request;
pub mod create_checkout_session_response;
pub mod create_connected_account_request;
pub mod create_connected_account_response;
pub mod create_coupon_request;
pub mod create_credit_grant_request;
pub mod create_entitlements_request;
pub mod create_feature_request;
pub mod create_metric_request;
pub mod create_o_auth_app_request;
pub mod create_onboarding_link_request;
pub mod create_plan_request;
pub mod create_product_request;
pub mod create_subscription_add_on;
pub mod create_subscription_components;
pub mod create_top_up_request;
pub mod create_webhook_endpoint_request;
pub mod created_webhook_endpoint;
pub mod credit_applies_to;
pub mod credit_balance_effective_entitlement_value;
pub mod credit_balance_explain;
pub mod credit_cap;
pub mod credit_caps;
pub mod credit_cost;
pub mod credit_cost_request;
pub mod credit_discount;
pub mod credit_exhausted_rule;
pub mod credit_exhausted_rule_invoice;
pub mod credit_exhausted_rule_pause;
pub mod credit_expiry_unit;
pub mod credit_fee;
pub mod credit_fee_structure;
pub mod credit_grant;
pub mod credit_grant_expired_event;
pub mod credit_grant_expired_event_data;
pub mod credit_grant_id;
pub mod credit_grant_kind;
pub mod credit_grant_lapse_reason;
pub mod credit_grant_list_response;
pub mod credit_grant_source;
pub mod credit_grant_status;
pub mod credit_grant_type;
pub mod credit_grant_updated_event;
pub mod credit_grant_updated_event_data;
pub mod credit_note;
pub mod credit_note_custom_properties_request;
pub mod credit_note_event;
pub mod credit_note_event_data;
pub mod credit_note_id;
pub mod credit_note_list_response;
pub mod credit_note_status;
pub mod credit_pack_expiry;
pub mod credit_pack_rollover;
pub mod credit_pack_unit;
pub mod credit_plan_fee;
pub mod credit_type;
pub mod credit_unit;
pub mod credit_unit_create_request;
pub mod credit_unit_list_response;
pub mod credit_unit_price;
pub mod credit_unit_price_list_response;
pub mod credit_unit_price_set_request;
pub mod credit_unit_update_request;
pub mod currency;
pub mod custom_property_definition;
pub mod custom_property_definition_create_request;
pub mod custom_property_definition_id;
pub mod custom_property_definition_list_response;
pub mod custom_property_definition_update_request;
pub mod custom_property_entity_type;
pub mod custom_property_type;
pub mod custom_tax_rate;
pub mod customer;
pub mod customer_create_request;
pub mod customer_details;
pub mod customer_event;
pub mod customer_event_data;
pub mod customer_id;
pub mod customer_list_response;
pub mod customer_patch_request;
pub mod customer_payment_method_id;
pub mod customer_portal_scope;
pub mod customer_portal_token_request;
pub mod customer_portal_token_response;
pub mod customer_signal_event_data;
pub mod customer_signal_webhook_event;
pub mod customer_type;
pub mod customer_update_request;
pub mod deciding_candidate;
pub mod decline_kind;
pub mod dimension_rate;
pub mod dimension_rates_plan_pricing;
pub mod discard_reason;
pub mod double_segmentation_matrix;
pub mod e_invoicing_finding;
pub mod e_invoicing_status;
pub mod effective_entitlement;
pub mod effective_entitlement_list_response;
pub mod effective_entitlement_value;
pub mod electronic_address;
pub mod entitlement;
pub mod entitlement_check;
pub mod entitlement_check_feature;
pub mod entitlement_check_limit;
pub mod entitlement_check_limit_behavior;
pub mod entitlement_check_period;
pub mod entitlement_check_reason;
pub mod entitlement_check_reason_type;
pub mod entitlement_condition;
pub mod entitlement_contribution;
pub mod entitlement_effect;
pub mod entitlement_id;
pub mod entitlement_level;
pub mod entitlement_level_state;
pub mod entitlement_list_response;
pub mod entitlement_overage_behavior;
pub mod entitlement_product_ref;
pub mod entitlement_snapshot;
pub mod entitlement_spec_request;
pub mod entitlement_tier;
pub mod entitlement_value;
pub mod error_code;
pub mod event;
pub mod event_change_response;
pub mod event_id;
pub mod event_type;
pub mod existing_price_ref;
pub mod existing_product_ref;
pub mod external_payment_method_config;
pub mod extra_component;
pub mod extra_recurring_billing_type_enum;
pub mod extra_recurring_fee_structure;
pub mod extra_recurring_plan_fee;
pub mod extra_recurring_pricing;
pub mod feature;
pub mod feature_id;
pub mod feature_kind;
pub mod feature_limit_spec;
pub mod feature_list_response;
pub mod feature_policy;
pub mod feature_ref;
pub mod feature_scope;
pub mod feature_status;
pub mod feature_type;
pub mod feature_value_spec;
pub mod feature_value_type;
pub mod fee;
pub mod fee_credit_unit;
pub mod fixed_discount;
pub mod fixed_window_reset_period;
pub mod get_checkout_session_response;
pub mod grouped_usage;
pub mod ingest_events_request;
pub mod ingest_events_response;
pub mod ingest_failure;
pub mod introspection_request;
pub mod invoice;
pub mod invoice_custom_properties_request;
pub mod invoice_documents_event;
pub mod invoice_documents_event_data;
pub mod invoice_event;
pub mod invoice_event_data;
pub mod invoice_id;
pub mod invoice_line_credit_unit;
pub mod invoice_line_item;
pub mod invoice_line_usage_breakdown;
pub mod invoice_line_usage_breakdown_item;
pub mod invoice_list_response;
pub mod invoice_payment_status;
pub mod invoice_status;
pub mod invoice_type;
pub mod invoicing_entity_id;
pub mod issue_license_request;
pub mod issue_license_response;
pub mod issue_offline_license_request;
pub mod json_config_value;
pub mod ledger_entry;
pub mod ledger_entry_id;
pub mod ledger_entry_type;
pub mod ledger_list_response;
pub mod level_explain;
pub mod license;
pub mod license_activation_code;
pub mod license_id;
pub mod license_list_response;
pub mod license_signing_key;
pub mod license_signing_key_status;
pub mod license_signing_keys_response;
pub mod license_status;
pub mod licensing_endpoints;
pub mod limit_counted_by;
pub mod linked_segmentation_matrix;
pub mod list_checkout_sessions_response;
pub mod list_customer_usage_costs_granularity;
pub mod list_subscription_usage_costs_granularity;
pub mod matrix_dimension;
pub mod matrix_plan_pricing;
pub mod matrix_pricing;
pub mod matrix_row;
pub mod metered_effective_entitlement_value;
pub mod metered_entitlement_spec;
pub mod metered_entitlement_usage;
pub mod metered_entitlement_value;
pub mod metered_feature_type;
pub mod metered_resolved_entitlement_value;
pub mod metric;
pub mod metric_dimension;
pub mod metric_event;
pub mod metric_event_data;
pub mod metric_filter;
pub mod metric_filter_operator;
pub mod metric_list_response;
pub mod metric_segmentation_matrix;
pub mod metric_summary;
pub mod metric_usage;
pub mod minimum_commitment;
pub mod minimum_commitment_input;
pub mod minimum_commitment_input_scope;
pub mod minimum_commitment_scope;
pub mod never_reset_period;
pub mod new_product_ref;
pub mod not_entitled_effective_entitlement_value;
pub mod number_config_value;
pub mod o_auth_app;
pub mod o_auth_app_id;
pub mod o_auth_app_with_secret;
pub mod o_auth_apps_response;
pub mod o_auth_error_code;
pub mod o_auth_error_response;
pub mod offer_application_source;
pub mod offer_applied_event_data;
pub mod offer_applied_webhook_event;
pub mod offer_grant_end_reason;
pub mod offer_grant_ended_event_data;
pub mod offer_grant_ended_webhook_event;
pub mod offer_grant_id;
pub mod offer_grant_type;
pub mod offer_id;
pub mod offline_license;
pub mod onboarding_link_response;
pub mod onboarding_mode;
pub mod one_time_fee;
pub mod one_time_fee_structure;
pub mod one_time_plan_fee;
pub mod one_time_pricing;
pub mod online_method_config;
pub mod online_methods_config;
pub mod online_payment_method_config;
pub mod organization_id;
pub mod package_plan_pricing;
pub mod package_pricing;
pub mod pagination_response;
pub mod patch_plan_request;
pub mod patch_wallet_request;
pub mod payment_event;
pub mod payment_method_info;
pub mod payment_method_type_enum;
pub mod payment_methods_config;
pub mod payment_status_enum;
pub mod payment_transaction_id;
pub mod payment_type_enum;
pub mod pending_scheduled_event;
pub mod per_unit_plan_pricing;
pub mod per_unit_pricing;
pub mod percentage_discount;
pub mod percentage_pricing;
pub mod plan;
pub mod plan_add_on_input;
pub mod plan_event;
pub mod plan_event_data;
pub mod plan_fee_credit_unit;
pub mod plan_id;
pub mod plan_list_response;
pub mod plan_option;
pub mod plan_option_id;
pub mod plan_status_enum;
pub mod plan_type_enum;
pub mod plan_usage_pricing_model;
pub mod plan_usage_pricing_model_dynamic;
pub mod plan_version_id;
pub mod plan_version_list_response;
pub mod plan_version_summary;
pub mod policy_at_limit;
pub mod policy_period;
pub mod policy_resets;
pub mod price_change_event_data;
pub mod price_change_line;
pub mod price_change_webhook_event;
pub mod price_component;
pub mod price_component_id;
pub mod price_component_input;
pub mod price_entry;
pub mod price_id;
pub mod price_input;
pub mod price_line_change;
pub mod pricing;
pub mod product;
pub mod product_event;
pub mod product_event_data;
pub mod product_family;
pub mod product_family_create_request;
pub mod product_family_id;
pub mod product_family_list_response;
pub mod product_fee_structure;
pub mod product_fee_type_enum;
pub mod product_id;
pub mod product_list_response;
pub mod product_ref;
pub mod products_scope;
pub mod property_config;
pub mod quote_event;
pub mod quote_event_data;
pub mod quote_id;
pub mod rate_card_plan_pricing;
pub mod rate_card_pricing;
pub mod rate_card_unmatched;
pub mod rate_fee;
pub mod rate_fee_structure;
pub mod rate_plan_fee;
pub mod rate_pricing;
pub mod record_invoice_payment_request;
pub mod recurring_fee;
pub mod refund_event_data;
pub mod refund_mode;
pub mod renewal_mode;
pub mod renewal_source;
pub mod renewal_upcoming_event_data;
pub mod renewal_upcoming_webhook_event;
pub mod replace_plan_request;
pub mod reset_period;
pub mod resolved_entitlement;
pub mod resolved_entitlement_list_response;
pub mod resolved_entitlement_value;
pub mod resource_id;
pub mod resource_type_id;
pub mod rest_error_response;
pub mod retention_contact_request_event_data;
pub mod retention_contact_request_webhook_event;
pub mod retention_offer_kind;
pub mod retention_outcome;
pub mod retention_session_event_data;
pub mod retention_session_id;
pub mod retention_session_webhook_event;
pub mod reversal_kind;
pub mod reverse_invoice_payment_request;
pub mod revocation_request;
pub mod revoke_license_request;
pub mod rollout_id;
pub mod rotated_secret;
pub mod scheduled_event_id;
pub mod scheduled_event_type;
pub mod select_option;
pub mod shipping_address;
pub mod sliding_window_reset_period;
pub mod slot_downgrade_policy_enum;
pub mod slot_fee;
pub mod slot_fee_structure;
pub mod slot_plan_fee;
pub mod slot_pricing;
pub mod slot_upgrade_policy_enum;
pub mod snapshot_entitlement;
pub mod snapshot_level;
pub mod spend_limit_alert_event_data;
pub mod spend_limit_alert_webhook_event;
pub mod spend_limit_id;
pub mod sub_line_item;
pub mod subscription;
pub mod subscription_activation_condition_enum;
pub mod subscription_add_on;
pub mod subscription_add_on_customization;
pub mod subscription_add_on_id;
pub mod subscription_add_on_parameterization;
pub mod subscription_add_on_price_override;
pub mod subscription_component;
pub mod subscription_coupon;
pub mod subscription_create_request;
pub mod subscription_credit;
pub mod subscription_details;
pub mod subscription_event;
pub mod subscription_event_data;
pub mod subscription_fee;
pub mod subscription_fee_billing_period_enum;
pub mod subscription_grant;
pub mod subscription_id;
pub mod subscription_list_response;
pub mod subscription_origin;
pub mod subscription_status_enum;
pub mod subscription_update_request;
pub mod subscription_update_response;
pub mod subscription_update_type;
pub mod tax_breakdown_item;
pub mod tax_exemption_type;
pub mod tenant_id;
pub mod term_rate;
pub mod text_config_value;
pub mod tier_row;
pub mod tiered_plan_pricing;
pub mod tiered_pricing;
pub mod token_introspection_response;
pub mod token_request;
pub mod token_response;
pub mod top_up_collection;
pub mod top_up_response;
pub mod top_up_status;
pub mod transaction;
pub mod trial_config;
pub mod trial_end_outcome;
pub mod trial_ended_event_data;
pub mod trial_ended_webhook_event;
pub mod trial_ending_event_data;
pub mod trial_ending_webhook_event;
pub mod unattributed_metric_usage;
pub mod unattributed_usage_response;
pub mod unit_conversion;
pub mod unit_conversion_rounding_enum;
pub mod update_add_on_request;
pub mod update_coupon_request;
pub mod update_entitlement_request;
pub mod update_feature_request;
pub mod update_metric_request;
pub mod update_product_request;
pub mod update_webhook_endpoint_request;
pub mod usage_at_zero;
pub mod usage_cost;
pub mod usage_cost_list_response;
pub mod usage_cost_row;
pub mod usage_cost_unit;
pub mod usage_event;
pub mod usage_event_list_response;
pub mod usage_fee;
pub mod usage_fee_structure;
pub mod usage_filter;
pub mod usage_limit_id;
pub mod usage_model_enum;
pub mod usage_plan_fee;
pub mod usage_pricing;
pub mod usage_pricing_model;
pub mod usage_pricing_model_dynamic;
pub mod usage_response;
pub mod usage_source;
pub mod void_event_request;
pub mod volume_plan_pricing;
pub mod volume_pricing;
pub mod wallet;
pub mod wallet_balance_low_event;
pub mod wallet_balance_low_event_data;
pub mod wallet_check;
pub mod wallet_credit_recovered_event;
pub mod wallet_credit_recovered_event_data;
pub mod wallet_credit_unrecovered_event;
pub mod wallet_credit_unrecovered_event_data;
pub mod wallet_debited_event;
pub mod wallet_debited_event_data;
pub mod wallet_depleted_event;
pub mod wallet_depleted_event_data;
pub mod wallet_funded_event;
pub mod wallet_funded_event_data;
pub mod wallet_list_response;
pub mod wallet_recovered_event;
pub mod wallet_recovered_event_data;
pub mod webhook_delivery;
pub mod webhook_delivery_id;
pub mod webhook_delivery_list_response;
pub mod webhook_delivery_status;
pub mod webhook_endpoint;
pub mod webhook_endpoint_disabled_reason;
pub mod webhook_endpoint_id;
pub mod webhook_endpoint_list_response;
pub mod webhook_endpoint_secret;
pub mod webhook_header;
pub mod webhook_header_input;
pub mod webhook_out_spend_limit_action;
pub mod webhook_out_spend_limit_set_by;
pub use self::{
    actor::Actor, actor_type::ActorType, add_on::AddOn, add_on_event::AddOnEvent,
    add_on_event_data::AddOnEventData, add_on_id::AddOnId, add_on_list_response::AddOnListResponse,
    address::Address, alert_id::AlertId, alert_triggered_event_data::AlertTriggeredEventData,
    alert_triggered_webhook_event::AlertTriggeredWebhookEvent,
    all_components_scope::AllComponentsScope, amend_event_request::AmendEventRequest,
    app_count_explain::AppCountExplain,
    app_counted_effective_entitlement_value::AppCountedEffectiveEntitlementValue,
    applied_coupon::AppliedCoupon, applied_coupon_detailed::AppliedCouponDetailed,
    applied_coupon_id::AppliedCouponId, attributed_to::AttributedTo,
    attributed_to_customer_variant::AttributedToCustomerVariant,
    attributed_to_type_variant::AttributedToTypeVariant, auto_top_up::AutoTopUp,
    auto_top_up_cap_reached_event::AutoTopUpCapReachedEvent,
    auto_top_up_cap_reached_event_data::AutoTopUpCapReachedEventData,
    auto_top_up_consent_changed_event::AutoTopUpConsentChangedEvent,
    auto_top_up_consent_changed_event_data::AutoTopUpConsentChangedEventData,
    auto_top_up_event::AutoTopUpEvent, auto_top_up_event_data::AutoTopUpEventData,
    auto_top_up_method::AutoTopUpMethod, auto_top_up_status::AutoTopUpStatus,
    auto_top_up_write_request::AutoTopUpWriteRequest, available_parameters::AvailableParameters,
    bank_account_id::BankAccountId,
    bank_transfer_payment_method_config::BankTransferPaymentMethodConfig,
    batch_job_chunk_id::BatchJobChunkId, batch_job_detail_response::BatchJobDetailResponse,
    batch_job_failures_response::BatchJobFailuresResponse, batch_job_id::BatchJobId,
    batch_job_item_failure_response::BatchJobItemFailureResponse,
    batch_job_list_response::BatchJobListResponse, batch_job_response::BatchJobResponse,
    batch_job_status::BatchJobStatus, batch_job_type::BatchJobType,
    billable_metric_id::BillableMetricId, billing_config::BillingConfig,
    billing_cycle_reset_period::BillingCycleResetPeriod,
    billing_metric_aggregate_enum::BillingMetricAggregateEnum,
    billing_period_enum::BillingPeriodEnum, billing_type::BillingType,
    billing_type_enum::BillingTypeEnum, boolean_config_value::BooleanConfigValue,
    boolean_effective_entitlement_value::BooleanEffectiveEntitlementValue,
    boolean_entitlement_value::BooleanEntitlementValue, boolean_feature_type::BooleanFeatureType,
    boolean_resolved_entitlement_value::BooleanResolvedEntitlementValue,
    calendar_reset_period::CalendarResetPeriod, calendar_unit::CalendarUnit,
    cancel_checkout_session_response::CancelCheckoutSessionResponse,
    cancel_subscription_request::CancelSubscriptionRequest,
    cancel_subscription_response::CancelSubscriptionResponse, capacity_fee::CapacityFee,
    capacity_fee_structure::CapacityFeeStructure, capacity_plan_fee::CapacityPlanFee,
    capacity_pricing::CapacityPricing, capacity_threshold::CapacityThreshold,
    checkout_payment_kept_as_credit_event::CheckoutPaymentKeptAsCreditEvent,
    checkout_payment_kept_as_credit_event_data::CheckoutPaymentKeptAsCreditEventData,
    checkout_session::CheckoutSession, checkout_session_id::CheckoutSessionId,
    checkout_session_status::CheckoutSessionStatus, checkout_type::CheckoutType,
    component_override::ComponentOverride, component_parameterization::ComponentParameterization,
    component_parameters::ComponentParameters, components_scope::ComponentsScope,
    config_effective_entitlement_value::ConfigEffectiveEntitlementValue,
    config_entitlement_value::ConfigEntitlementValue, config_feature_type::ConfigFeatureType,
    config_resolved_entitlement_value::ConfigResolvedEntitlementValue, config_value::ConfigValue,
    config_value_type::ConfigValueType, connected_account::ConnectedAccount,
    connected_account_id::ConnectedAccountId,
    connected_accounts_response::ConnectedAccountsResponse, connection_status::ConnectionStatus,
    connection_type::ConnectionType, country_code::CountryCode, coupon::Coupon,
    coupon_credit_scope::CouponCreditScope, coupon_discount::CouponDiscount,
    coupon_event::CouponEvent, coupon_event_data::CouponEventData, coupon_filter::CouponFilter,
    coupon_id::CouponId, coupon_line_item::CouponLineItem,
    coupon_list_response::CouponListResponse, create_add_on_request::CreateAddOnRequest,
    create_checkout_session_request::CreateCheckoutSessionRequest,
    create_checkout_session_response::CreateCheckoutSessionResponse,
    create_connected_account_request::CreateConnectedAccountRequest,
    create_connected_account_response::CreateConnectedAccountResponse,
    create_coupon_request::CreateCouponRequest,
    create_credit_grant_request::CreateCreditGrantRequest,
    create_entitlements_request::CreateEntitlementsRequest,
    create_feature_request::CreateFeatureRequest, create_metric_request::CreateMetricRequest,
    create_o_auth_app_request::CreateOAuthAppRequest,
    create_onboarding_link_request::CreateOnboardingLinkRequest,
    create_plan_request::CreatePlanRequest, create_product_request::CreateProductRequest,
    create_subscription_add_on::CreateSubscriptionAddOn,
    create_subscription_components::CreateSubscriptionComponents,
    create_top_up_request::CreateTopUpRequest,
    create_webhook_endpoint_request::CreateWebhookEndpointRequest,
    created_webhook_endpoint::CreatedWebhookEndpoint, credit_applies_to::CreditAppliesTo,
    credit_balance_effective_entitlement_value::CreditBalanceEffectiveEntitlementValue,
    credit_balance_explain::CreditBalanceExplain, credit_cap::CreditCap, credit_caps::CreditCaps,
    credit_cost::CreditCost, credit_cost_request::CreditCostRequest,
    credit_discount::CreditDiscount, credit_exhausted_rule::CreditExhaustedRule,
    credit_exhausted_rule_invoice::CreditExhaustedRuleInvoice,
    credit_exhausted_rule_pause::CreditExhaustedRulePause, credit_expiry_unit::CreditExpiryUnit,
    credit_fee::CreditFee, credit_fee_structure::CreditFeeStructure, credit_grant::CreditGrant,
    credit_grant_expired_event::CreditGrantExpiredEvent,
    credit_grant_expired_event_data::CreditGrantExpiredEventData, credit_grant_id::CreditGrantId,
    credit_grant_kind::CreditGrantKind, credit_grant_lapse_reason::CreditGrantLapseReason,
    credit_grant_list_response::CreditGrantListResponse, credit_grant_source::CreditGrantSource,
    credit_grant_status::CreditGrantStatus, credit_grant_type::CreditGrantType,
    credit_grant_updated_event::CreditGrantUpdatedEvent,
    credit_grant_updated_event_data::CreditGrantUpdatedEventData, credit_note::CreditNote,
    credit_note_custom_properties_request::CreditNoteCustomPropertiesRequest,
    credit_note_event::CreditNoteEvent, credit_note_event_data::CreditNoteEventData,
    credit_note_id::CreditNoteId, credit_note_list_response::CreditNoteListResponse,
    credit_note_status::CreditNoteStatus, credit_pack_expiry::CreditPackExpiry,
    credit_pack_rollover::CreditPackRollover, credit_pack_unit::CreditPackUnit,
    credit_plan_fee::CreditPlanFee, credit_type::CreditType, credit_unit::CreditUnit,
    credit_unit_create_request::CreditUnitCreateRequest,
    credit_unit_list_response::CreditUnitListResponse, credit_unit_price::CreditUnitPrice,
    credit_unit_price_list_response::CreditUnitPriceListResponse,
    credit_unit_price_set_request::CreditUnitPriceSetRequest,
    credit_unit_update_request::CreditUnitUpdateRequest, currency::Currency,
    custom_property_definition::CustomPropertyDefinition,
    custom_property_definition_create_request::CustomPropertyDefinitionCreateRequest,
    custom_property_definition_id::CustomPropertyDefinitionId,
    custom_property_definition_list_response::CustomPropertyDefinitionListResponse,
    custom_property_definition_update_request::CustomPropertyDefinitionUpdateRequest,
    custom_property_entity_type::CustomPropertyEntityType,
    custom_property_type::CustomPropertyType, custom_tax_rate::CustomTaxRate, customer::Customer,
    customer_create_request::CustomerCreateRequest, customer_details::CustomerDetails,
    customer_event::CustomerEvent, customer_event_data::CustomerEventData, customer_id::CustomerId,
    customer_list_response::CustomerListResponse, customer_patch_request::CustomerPatchRequest,
    customer_payment_method_id::CustomerPaymentMethodId,
    customer_portal_scope::CustomerPortalScope,
    customer_portal_token_request::CustomerPortalTokenRequest,
    customer_portal_token_response::CustomerPortalTokenResponse,
    customer_signal_event_data::CustomerSignalEventData,
    customer_signal_webhook_event::CustomerSignalWebhookEvent, customer_type::CustomerType,
    customer_update_request::CustomerUpdateRequest, deciding_candidate::DecidingCandidate,
    decline_kind::DeclineKind, dimension_rate::DimensionRate,
    dimension_rates_plan_pricing::DimensionRatesPlanPricing, discard_reason::DiscardReason,
    double_segmentation_matrix::DoubleSegmentationMatrix, e_invoicing_finding::EInvoicingFinding,
    e_invoicing_status::EInvoicingStatus, effective_entitlement::EffectiveEntitlement,
    effective_entitlement_list_response::EffectiveEntitlementListResponse,
    effective_entitlement_value::EffectiveEntitlementValue, electronic_address::ElectronicAddress,
    entitlement::Entitlement, entitlement_check::EntitlementCheck,
    entitlement_check_feature::EntitlementCheckFeature,
    entitlement_check_limit::EntitlementCheckLimit,
    entitlement_check_limit_behavior::EntitlementCheckLimitBehavior,
    entitlement_check_period::EntitlementCheckPeriod,
    entitlement_check_reason::EntitlementCheckReason,
    entitlement_check_reason_type::EntitlementCheckReasonType,
    entitlement_condition::EntitlementCondition, entitlement_contribution::EntitlementContribution,
    entitlement_effect::EntitlementEffect, entitlement_id::EntitlementId,
    entitlement_level::EntitlementLevel, entitlement_level_state::EntitlementLevelState,
    entitlement_list_response::EntitlementListResponse,
    entitlement_overage_behavior::EntitlementOverageBehavior,
    entitlement_product_ref::EntitlementProductRef, entitlement_snapshot::EntitlementSnapshot,
    entitlement_spec_request::EntitlementSpecRequest, entitlement_tier::EntitlementTier,
    entitlement_value::EntitlementValue, error_code::ErrorCode, event::Event,
    event_change_response::EventChangeResponse, event_id::EventId, event_type::EventType,
    existing_price_ref::ExistingPriceRef, existing_product_ref::ExistingProductRef,
    external_payment_method_config::ExternalPaymentMethodConfig, extra_component::ExtraComponent,
    extra_recurring_billing_type_enum::ExtraRecurringBillingTypeEnum,
    extra_recurring_fee_structure::ExtraRecurringFeeStructure,
    extra_recurring_plan_fee::ExtraRecurringPlanFee,
    extra_recurring_pricing::ExtraRecurringPricing, feature::Feature, feature_id::FeatureId,
    feature_kind::FeatureKind, feature_limit_spec::FeatureLimitSpec,
    feature_list_response::FeatureListResponse, feature_policy::FeaturePolicy,
    feature_ref::FeatureRef, feature_scope::FeatureScope, feature_status::FeatureStatus,
    feature_type::FeatureType, feature_value_spec::FeatureValueSpec,
    feature_value_type::FeatureValueType, fee::Fee, fee_credit_unit::FeeCreditUnit,
    fixed_discount::FixedDiscount, fixed_window_reset_period::FixedWindowResetPeriod,
    get_checkout_session_response::GetCheckoutSessionResponse, grouped_usage::GroupedUsage,
    ingest_events_request::IngestEventsRequest, ingest_events_response::IngestEventsResponse,
    ingest_failure::IngestFailure, introspection_request::IntrospectionRequest, invoice::Invoice,
    invoice_custom_properties_request::InvoiceCustomPropertiesRequest,
    invoice_documents_event::InvoiceDocumentsEvent,
    invoice_documents_event_data::InvoiceDocumentsEventData, invoice_event::InvoiceEvent,
    invoice_event_data::InvoiceEventData, invoice_id::InvoiceId,
    invoice_line_credit_unit::InvoiceLineCreditUnit, invoice_line_item::InvoiceLineItem,
    invoice_line_usage_breakdown::InvoiceLineUsageBreakdown,
    invoice_line_usage_breakdown_item::InvoiceLineUsageBreakdownItem,
    invoice_list_response::InvoiceListResponse, invoice_payment_status::InvoicePaymentStatus,
    invoice_status::InvoiceStatus, invoice_type::InvoiceType,
    invoicing_entity_id::InvoicingEntityId, issue_license_request::IssueLicenseRequest,
    issue_license_response::IssueLicenseResponse,
    issue_offline_license_request::IssueOfflineLicenseRequest, json_config_value::JsonConfigValue,
    ledger_entry::LedgerEntry, ledger_entry_id::LedgerEntryId, ledger_entry_type::LedgerEntryType,
    ledger_list_response::LedgerListResponse, level_explain::LevelExplain, license::License,
    license_activation_code::LicenseActivationCode, license_id::LicenseId,
    license_list_response::LicenseListResponse, license_signing_key::LicenseSigningKey,
    license_signing_key_status::LicenseSigningKeyStatus,
    license_signing_keys_response::LicenseSigningKeysResponse, license_status::LicenseStatus,
    licensing_endpoints::LicensingEndpoints, limit_counted_by::LimitCountedBy,
    linked_segmentation_matrix::LinkedSegmentationMatrix,
    list_checkout_sessions_response::ListCheckoutSessionsResponse,
    list_customer_usage_costs_granularity::ListCustomerUsageCostsGranularity,
    list_subscription_usage_costs_granularity::ListSubscriptionUsageCostsGranularity,
    matrix_dimension::MatrixDimension, matrix_plan_pricing::MatrixPlanPricing,
    matrix_pricing::MatrixPricing, matrix_row::MatrixRow,
    metered_effective_entitlement_value::MeteredEffectiveEntitlementValue,
    metered_entitlement_spec::MeteredEntitlementSpec,
    metered_entitlement_usage::MeteredEntitlementUsage,
    metered_entitlement_value::MeteredEntitlementValue, metered_feature_type::MeteredFeatureType,
    metered_resolved_entitlement_value::MeteredResolvedEntitlementValue, metric::Metric,
    metric_dimension::MetricDimension, metric_event::MetricEvent,
    metric_event_data::MetricEventData, metric_filter::MetricFilter,
    metric_filter_operator::MetricFilterOperator, metric_list_response::MetricListResponse,
    metric_segmentation_matrix::MetricSegmentationMatrix, metric_summary::MetricSummary,
    metric_usage::MetricUsage, minimum_commitment::MinimumCommitment,
    minimum_commitment_input::MinimumCommitmentInput,
    minimum_commitment_input_scope::MinimumCommitmentInputScope,
    minimum_commitment_scope::MinimumCommitmentScope, never_reset_period::NeverResetPeriod,
    new_product_ref::NewProductRef,
    not_entitled_effective_entitlement_value::NotEntitledEffectiveEntitlementValue,
    number_config_value::NumberConfigValue, o_auth_app::OAuthApp, o_auth_app_id::OAuthAppId,
    o_auth_app_with_secret::OAuthAppWithSecret, o_auth_apps_response::OAuthAppsResponse,
    o_auth_error_code::OAuthErrorCode, o_auth_error_response::OAuthErrorResponse,
    offer_application_source::OfferApplicationSource,
    offer_applied_event_data::OfferAppliedEventData,
    offer_applied_webhook_event::OfferAppliedWebhookEvent,
    offer_grant_end_reason::OfferGrantEndReason,
    offer_grant_ended_event_data::OfferGrantEndedEventData,
    offer_grant_ended_webhook_event::OfferGrantEndedWebhookEvent, offer_grant_id::OfferGrantId,
    offer_grant_type::OfferGrantType, offer_id::OfferId, offline_license::OfflineLicense,
    onboarding_link_response::OnboardingLinkResponse, onboarding_mode::OnboardingMode,
    one_time_fee::OneTimeFee, one_time_fee_structure::OneTimeFeeStructure,
    one_time_plan_fee::OneTimePlanFee, one_time_pricing::OneTimePricing,
    online_method_config::OnlineMethodConfig, online_methods_config::OnlineMethodsConfig,
    online_payment_method_config::OnlinePaymentMethodConfig, organization_id::OrganizationId,
    package_plan_pricing::PackagePlanPricing, package_pricing::PackagePricing,
    pagination_response::PaginationResponse, patch_plan_request::PatchPlanRequest,
    patch_wallet_request::PatchWalletRequest, payment_event::PaymentEvent,
    payment_method_info::PaymentMethodInfo, payment_method_type_enum::PaymentMethodTypeEnum,
    payment_methods_config::PaymentMethodsConfig, payment_status_enum::PaymentStatusEnum,
    payment_transaction_id::PaymentTransactionId, payment_type_enum::PaymentTypeEnum,
    pending_scheduled_event::PendingScheduledEvent, per_unit_plan_pricing::PerUnitPlanPricing,
    per_unit_pricing::PerUnitPricing, percentage_discount::PercentageDiscount,
    percentage_pricing::PercentagePricing, plan::Plan, plan_add_on_input::PlanAddOnInput,
    plan_event::PlanEvent, plan_event_data::PlanEventData, plan_fee_credit_unit::PlanFeeCreditUnit,
    plan_id::PlanId, plan_list_response::PlanListResponse, plan_option::PlanOption,
    plan_option_id::PlanOptionId, plan_status_enum::PlanStatusEnum, plan_type_enum::PlanTypeEnum,
    plan_usage_pricing_model::PlanUsagePricingModel,
    plan_usage_pricing_model_dynamic::PlanUsagePricingModelDynamic, plan_version_id::PlanVersionId,
    plan_version_list_response::PlanVersionListResponse, plan_version_summary::PlanVersionSummary,
    policy_at_limit::PolicyAtLimit, policy_period::PolicyPeriod, policy_resets::PolicyResets,
    price_change_event_data::PriceChangeEventData, price_change_line::PriceChangeLine,
    price_change_webhook_event::PriceChangeWebhookEvent, price_component::PriceComponent,
    price_component_id::PriceComponentId, price_component_input::PriceComponentInput,
    price_entry::PriceEntry, price_id::PriceId, price_input::PriceInput,
    price_line_change::PriceLineChange, pricing::Pricing, product::Product,
    product_event::ProductEvent, product_event_data::ProductEventData,
    product_family::ProductFamily, product_family_create_request::ProductFamilyCreateRequest,
    product_family_id::ProductFamilyId, product_family_list_response::ProductFamilyListResponse,
    product_fee_structure::ProductFeeStructure, product_fee_type_enum::ProductFeeTypeEnum,
    product_id::ProductId, product_list_response::ProductListResponse, product_ref::ProductRef,
    products_scope::ProductsScope, property_config::PropertyConfig, quote_event::QuoteEvent,
    quote_event_data::QuoteEventData, quote_id::QuoteId,
    rate_card_plan_pricing::RateCardPlanPricing, rate_card_pricing::RateCardPricing,
    rate_card_unmatched::RateCardUnmatched, rate_fee::RateFee,
    rate_fee_structure::RateFeeStructure, rate_plan_fee::RatePlanFee, rate_pricing::RatePricing,
    record_invoice_payment_request::RecordInvoicePaymentRequest, recurring_fee::RecurringFee,
    refund_event_data::RefundEventData, refund_mode::RefundMode, renewal_mode::RenewalMode,
    renewal_source::RenewalSource, renewal_upcoming_event_data::RenewalUpcomingEventData,
    renewal_upcoming_webhook_event::RenewalUpcomingWebhookEvent,
    replace_plan_request::ReplacePlanRequest, reset_period::ResetPeriod,
    resolved_entitlement::ResolvedEntitlement,
    resolved_entitlement_list_response::ResolvedEntitlementListResponse,
    resolved_entitlement_value::ResolvedEntitlementValue, resource_id::ResourceId,
    resource_type_id::ResourceTypeId, rest_error_response::RestErrorResponse,
    retention_contact_request_event_data::RetentionContactRequestEventData,
    retention_contact_request_webhook_event::RetentionContactRequestWebhookEvent,
    retention_offer_kind::RetentionOfferKind, retention_outcome::RetentionOutcome,
    retention_session_event_data::RetentionSessionEventData,
    retention_session_id::RetentionSessionId,
    retention_session_webhook_event::RetentionSessionWebhookEvent, reversal_kind::ReversalKind,
    reverse_invoice_payment_request::ReverseInvoicePaymentRequest,
    revocation_request::RevocationRequest, revoke_license_request::RevokeLicenseRequest,
    rollout_id::RolloutId, rotated_secret::RotatedSecret, scheduled_event_id::ScheduledEventId,
    scheduled_event_type::ScheduledEventType, select_option::SelectOption,
    shipping_address::ShippingAddress, sliding_window_reset_period::SlidingWindowResetPeriod,
    slot_downgrade_policy_enum::SlotDowngradePolicyEnum, slot_fee::SlotFee,
    slot_fee_structure::SlotFeeStructure, slot_plan_fee::SlotPlanFee, slot_pricing::SlotPricing,
    slot_upgrade_policy_enum::SlotUpgradePolicyEnum, snapshot_entitlement::SnapshotEntitlement,
    snapshot_level::SnapshotLevel, spend_limit_alert_event_data::SpendLimitAlertEventData,
    spend_limit_alert_webhook_event::SpendLimitAlertWebhookEvent, spend_limit_id::SpendLimitId,
    sub_line_item::SubLineItem, subscription::Subscription,
    subscription_activation_condition_enum::SubscriptionActivationConditionEnum,
    subscription_add_on::SubscriptionAddOn,
    subscription_add_on_customization::SubscriptionAddOnCustomization,
    subscription_add_on_id::SubscriptionAddOnId,
    subscription_add_on_parameterization::SubscriptionAddOnParameterization,
    subscription_add_on_price_override::SubscriptionAddOnPriceOverride,
    subscription_component::SubscriptionComponent, subscription_coupon::SubscriptionCoupon,
    subscription_create_request::SubscriptionCreateRequest,
    subscription_credit::SubscriptionCredit, subscription_details::SubscriptionDetails,
    subscription_event::SubscriptionEvent, subscription_event_data::SubscriptionEventData,
    subscription_fee::SubscriptionFee,
    subscription_fee_billing_period_enum::SubscriptionFeeBillingPeriodEnum,
    subscription_grant::SubscriptionGrant, subscription_id::SubscriptionId,
    subscription_list_response::SubscriptionListResponse, subscription_origin::SubscriptionOrigin,
    subscription_status_enum::SubscriptionStatusEnum,
    subscription_update_request::SubscriptionUpdateRequest,
    subscription_update_response::SubscriptionUpdateResponse,
    subscription_update_type::SubscriptionUpdateType, tax_breakdown_item::TaxBreakdownItem,
    tax_exemption_type::TaxExemptionType, tenant_id::TenantId, term_rate::TermRate,
    text_config_value::TextConfigValue, tier_row::TierRow, tiered_plan_pricing::TieredPlanPricing,
    tiered_pricing::TieredPricing, token_introspection_response::TokenIntrospectionResponse,
    token_request::TokenRequest, token_response::TokenResponse, top_up_collection::TopUpCollection,
    top_up_response::TopUpResponse, top_up_status::TopUpStatus, transaction::Transaction,
    trial_config::TrialConfig, trial_end_outcome::TrialEndOutcome,
    trial_ended_event_data::TrialEndedEventData, trial_ended_webhook_event::TrialEndedWebhookEvent,
    trial_ending_event_data::TrialEndingEventData,
    trial_ending_webhook_event::TrialEndingWebhookEvent,
    unattributed_metric_usage::UnattributedMetricUsage,
    unattributed_usage_response::UnattributedUsageResponse, unit_conversion::UnitConversion,
    unit_conversion_rounding_enum::UnitConversionRoundingEnum,
    update_add_on_request::UpdateAddOnRequest, update_coupon_request::UpdateCouponRequest,
    update_entitlement_request::UpdateEntitlementRequest,
    update_feature_request::UpdateFeatureRequest, update_metric_request::UpdateMetricRequest,
    update_product_request::UpdateProductRequest,
    update_webhook_endpoint_request::UpdateWebhookEndpointRequest, usage_at_zero::UsageAtZero,
    usage_cost::UsageCost, usage_cost_list_response::UsageCostListResponse,
    usage_cost_row::UsageCostRow, usage_cost_unit::UsageCostUnit, usage_event::UsageEvent,
    usage_event_list_response::UsageEventListResponse, usage_fee::UsageFee,
    usage_fee_structure::UsageFeeStructure, usage_filter::UsageFilter,
    usage_limit_id::UsageLimitId, usage_model_enum::UsageModelEnum, usage_plan_fee::UsagePlanFee,
    usage_pricing::UsagePricing, usage_pricing_model::UsagePricingModel,
    usage_pricing_model_dynamic::UsagePricingModelDynamic, usage_response::UsageResponse,
    usage_source::UsageSource, void_event_request::VoidEventRequest,
    volume_plan_pricing::VolumePlanPricing, volume_pricing::VolumePricing, wallet::Wallet,
    wallet_balance_low_event::WalletBalanceLowEvent,
    wallet_balance_low_event_data::WalletBalanceLowEventData, wallet_check::WalletCheck,
    wallet_credit_recovered_event::WalletCreditRecoveredEvent,
    wallet_credit_recovered_event_data::WalletCreditRecoveredEventData,
    wallet_credit_unrecovered_event::WalletCreditUnrecoveredEvent,
    wallet_credit_unrecovered_event_data::WalletCreditUnrecoveredEventData,
    wallet_debited_event::WalletDebitedEvent, wallet_debited_event_data::WalletDebitedEventData,
    wallet_depleted_event::WalletDepletedEvent,
    wallet_depleted_event_data::WalletDepletedEventData, wallet_funded_event::WalletFundedEvent,
    wallet_funded_event_data::WalletFundedEventData, wallet_list_response::WalletListResponse,
    wallet_recovered_event::WalletRecoveredEvent,
    wallet_recovered_event_data::WalletRecoveredEventData, webhook_delivery::WebhookDelivery,
    webhook_delivery_id::WebhookDeliveryId,
    webhook_delivery_list_response::WebhookDeliveryListResponse,
    webhook_delivery_status::WebhookDeliveryStatus, webhook_endpoint::WebhookEndpoint,
    webhook_endpoint_disabled_reason::WebhookEndpointDisabledReason,
    webhook_endpoint_id::WebhookEndpointId,
    webhook_endpoint_list_response::WebhookEndpointListResponse,
    webhook_endpoint_secret::WebhookEndpointSecret, webhook_header::WebhookHeader,
    webhook_header_input::WebhookHeaderInput,
    webhook_out_spend_limit_action::WebhookOutSpendLimitAction,
    webhook_out_spend_limit_set_by::WebhookOutSpendLimitSetBy,
};

impl crate::request::QueryParamValue for chrono::DateTime<chrono::Utc> {
    fn encode(&self) -> String {
        self.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
    }
}

impl crate::request::QueryParamValue for chrono::NaiveDate {
    fn encode(&self) -> String {
        self.to_string()
    }
}
