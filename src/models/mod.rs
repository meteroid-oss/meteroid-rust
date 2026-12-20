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

pub mod accept_feature_request;
pub mod accept_quote;
pub mod acquisition;
pub mod acquisition_motion;
pub mod activation;
pub mod activation_code;
pub mod actor_kind;
pub mod add_on;
pub mod add_on_changes;
pub mod add_on_end;
pub mod add_on_end_input;
pub mod add_on_id;
pub mod add_on_kept;
pub mod add_on_list;
pub mod add_on_override;
pub mod add_on_purchase;
pub mod add_on_ref;
pub mod add_on_removed;
pub mod addon_archived_event;
pub mod addon_created_event;
pub mod addon_updated_event;
pub mod address;
pub mod adoption_account;
pub mod adoption_account_list;
pub mod adoption_milestone;
pub mod after_trial;
pub mod aggregation;
pub mod alert_id;
pub mod alert_period;
pub mod alert_triggered_event;
pub mod alert_triggered_event_data;
pub mod amend_event;
pub mod amend_subscription;
pub mod amendment_summary;
pub mod amounts_in;
pub mod api_token_id;
pub mod app_count;
pub mod app_count_explain;
pub mod applied_coupon;
pub mod applied_coupon_id;
pub mod applied_coupon_status;
pub mod applies_to;
pub mod apply_offer;
pub mod at_limit;
pub mod at_zero;
pub mod attributed_to;
pub mod attribution_preview;
pub mod auto_top_up;
pub mod auto_top_up_cap_reached_event_data;
pub mod auto_top_up_consent_changed_event_data;
pub mod auto_top_up_failed_event_data;
pub mod auto_top_up_input;
pub mod auto_top_up_method;
pub mod auto_top_up_status;
pub mod await_payment;
pub mod bank_transfer_payment;
pub mod billable_metric_id;
pub mod billed_first;
pub mod billing;
pub mod billing_cycle_reset;
pub mod boolean_feature;
pub mod cadence;
pub mod calendar_reset;
pub mod caller;
pub mod cancel_quote;
pub mod cancel_rollout;
pub mod cancel_subscription;
pub mod cancel_without_payment_method;
pub mod cancellable_anytime;
pub mod cancellable_at_term_end;
pub mod cancellable_with_fee;
pub mod cancellation;
pub mod cancellation_confirmed;
pub mod cancellation_reason;
pub mod cancellation_reason_input;
pub mod cancellation_reason_recorded;
pub mod cancellation_session;
pub mod card_extra;
pub mod card_level;
pub mod card_levels;
pub mod card_price;
pub mod catalog_key;
pub mod catalog_ref_input;
pub mod change_actor;
pub mod change_checkout;
pub mod change_checkout_input;
pub mod change_level;
pub mod change_plan;
pub mod change_preview;
pub mod change_quantity;
pub mod change_result;
pub mod change_status;
pub mod charge;
pub mod charge_changes;
pub mod charge_origin;
pub mod charge_override;
pub mod charge_price;
pub mod check_coupon;
pub mod check_entitlement;
pub mod check_hint;
pub mod check_level;
pub mod check_reason;
pub mod check_reason_type;
pub mod checkout_add_on;
pub mod checkout_invoicing;
pub mod checkout_kind;
pub mod checkout_payment_kept_as_credit_event_data;
pub mod checkout_session;
pub mod checkout_session_id;
pub mod checkout_session_list;
pub mod checkout_session_payment_kept_as_credit_event;
pub mod checkout_status;
pub mod connected_account;
pub mod connected_account_id;
pub mod connected_account_list;
pub mod connection_status;
pub mod connection_type;
pub mod contract_charge;
pub mod contract_charge_type;
pub mod contract_value;
pub mod contribution;
pub mod conversion_error;
pub mod convert_without_payment_method;
pub mod cost_bucket;
pub mod cost_input;
pub mod country_code;
pub mod coupon;
pub mod coupon_applies_to;
pub mod coupon_applies_to_patch;
pub mod coupon_archived_event;
pub mod coupon_charge_kind;
pub mod coupon_check;
pub mod coupon_created_event;
pub mod coupon_discount;
pub mod coupon_eligibility;
pub mod coupon_id;
pub mod coupon_list;
pub mod coupon_property_match;
pub mod coupon_ref;
pub mod coupon_refusal;
pub mod coupon_refusal_code;
pub mod coupon_refusal_reason;
pub mod coupon_status;
pub mod coupon_updated_event;
pub mod create_add_on;
pub mod create_charges;
pub mod create_checkout_session;
pub mod create_connected_account;
pub mod create_coupon;
pub mod create_credit_grant;
pub mod create_credit_unit;
pub mod create_custom_property_definition;
pub mod create_customer;
pub mod create_entitlement_override;
pub mod create_feature;
pub mod create_feature_request;
pub mod create_feature_request_item;
pub mod create_invoice;
pub mod create_license;
pub mod create_managed_quantity;
pub mod create_metric;
pub mod create_o_auth_app;
pub mod create_offer;
pub mod create_onboarding_link;
pub mod create_phase;
pub mod create_plan;
pub mod create_plan_entitlement;
pub mod create_portal_token;
pub mod create_product;
pub mod create_product_family;
pub mod create_quote;
pub mod create_rate_card;
pub mod create_resource_type;
pub mod create_retention_offer;
pub mod create_retention_reason;
pub mod create_rollout;
pub mod create_spend_limit;
pub mod create_subscription;
pub mod create_subscription_add_on;
pub mod create_top_up;
pub mod create_webhook_endpoint;
pub mod created_connected_account;
pub mod created_o_auth_app;
pub mod created_webhook_endpoint;
pub mod credit_balance_explain;
pub mod credit_discount;
pub mod credit_grant;
pub mod credit_grant_expired_event;
pub mod credit_grant_expired_event_data;
pub mod credit_grant_id;
pub mod credit_grant_updated_event;
pub mod credit_grant_updated_event_data;
pub mod credit_note;
pub mod credit_note_created_event;
pub mod credit_note_finalized_event;
pub mod credit_note_id;
pub mod credit_note_list;
pub mod credit_note_origin;
pub mod credit_note_ref;
pub mod credit_note_status;
pub mod credit_note_type;
pub mod credit_note_voided_event;
pub mod credit_overage_price;
pub mod credit_rule;
pub mod credit_scope;
pub mod credit_unit;
pub mod credit_unit_id;
pub mod credit_unit_list;
pub mod credit_unit_ref;
pub mod credited_line;
pub mod credited_sub_line;
pub mod credits_locked;
pub mod current_period;
pub mod custom_card_price;
pub mod custom_minimum;
pub mod custom_property_config;
pub mod custom_property_definition;
pub mod custom_property_definition_id;
pub mod custom_property_definition_list;
pub mod custom_property_entity;
pub mod custom_property_option;
pub mod custom_property_type;
pub mod custom_tax_rate;
pub mod custom_trial;
pub mod customer;
pub mod customer_actions;
pub mod customer_adoption;
pub mod customer_attribution;
pub mod customer_created_event;
pub mod customer_credit_grant;
pub mod customer_credit_grant_list;
pub mod customer_entitlement;
pub mod customer_entitlement_read;
pub mod customer_id;
pub mod customer_invoicing;
pub mod customer_invoicing_input;
pub mod customer_kind;
pub mod customer_list;
pub mod customer_payment_method_id;
pub mod customer_ref;
pub mod customer_signal_escalated_event;
pub mod customer_signal_event_data;
pub mod customer_signal_raised_event;
pub mod customer_signal_resolved_event;
pub mod customer_signal_summary;
pub mod customer_tax;
pub mod customer_tax_input;
pub mod customer_updated_event;
pub mod dated_add_on;
pub mod dated_discount;
pub mod dates;
pub mod days_duration;
pub mod deciding_candidate;
pub mod decline_feature_request;
pub mod default_reach;
pub mod deleted_invoice;
pub mod delivery_status;
pub mod denomination;
pub mod denomination_input;
pub mod dimension_rate;
pub mod dimension_rates_model;
pub mod direction;
pub mod disabled_reason;
pub mod discard_reason;
pub mod discount_value;
pub mod document;
pub mod document_coupon;
pub mod document_customer;
pub mod document_files;
pub mod document_line;
pub mod document_tax;
pub mod document_type;
pub mod dunning_status;
pub mod duplicate_quote;
pub mod duration_input;
pub mod duration_model;
pub mod dynamic_model;
pub mod e_invoicing_status;
pub mod early_termination;
pub mod edition;
pub mod electronic_address;
pub mod end_term_early_input;
pub mod entitlement;
pub mod entitlement_alert_event_data;
pub mod entitlement_check;
pub mod entitlement_effect;
pub mod entitlement_history;
pub mod entitlement_id;
pub mod entitlement_input;
pub mod entitlement_level;
pub mod entitlement_limit_reached_event;
pub mod entitlement_override_ended_event;
pub mod entitlement_override_ending_soon_event;
pub mod entitlement_override_list;
pub mod entitlement_owner;
pub mod entitlement_snapshot;
pub mod entitlement_tier;
pub mod entitlement_usage_threshold_reached_event;
pub mod entitlement_value;
pub mod entity_activity_id;
pub mod estimate_usage;
pub mod event_actor;
pub mod event_actor_type;
pub mod event_change;
pub mod event_cost;
pub mod event_id;
pub mod event_property_value;
pub mod event_type;
pub mod expiry;
pub mod expiry_unit;
pub mod extend_trial;
pub mod external_payment;
pub mod extra_kind;
pub mod feature;
pub mod feature_id;
pub mod feature_kind;
pub mod feature_list;
pub mod feature_ref;
pub mod feature_request;
pub mod feature_request_created_event;
pub mod feature_request_grant_input;
pub mod feature_request_item;
pub mod feature_request_list;
pub mod feature_request_resolved_event;
pub mod feature_request_source;
pub mod feature_request_status;
pub mod feature_status;
pub mod feature_type;
pub mod feature_value_type;
pub mod field_error;
pub mod field_error_code;
pub mod filter;
pub mod filter_op;
pub mod first_charge_estimate;
pub mod fixed_discount;
pub mod fixed_quantity;
pub mod fixed_termination_fee;
pub mod fixed_window_reset;
pub mod flat_model;
pub mod forever_duration;
pub mod get_plan_version;
pub mod graduated_model;
pub mod grant_dates;
pub mod grant_kind;
pub mod grant_lapse_reason;
pub mod grant_source;
pub mod grant_status;
pub mod grant_type;
pub mod granted_credit_amount;
pub mod granted_credits;
pub mod granularity;
pub mod included_by;
pub mod ingest_event;
pub mod ingest_events;
pub mod ingest_events_result;
pub mod ingest_rejection;
pub mod ingest_segment_events_customer;
pub mod invitation;
pub mod invoice;
pub mod invoice_accounting_pdf_generated_event;
pub mod invoice_closed_event;
pub mod invoice_consolidated_event;
pub mod invoice_created_event;
pub mod invoice_deleted_event;
pub mod invoice_finalize_failed_event;
pub mod invoice_finalize_failed_event_data;
pub mod invoice_finalize_failure_reason;
pub mod invoice_finalized_event;
pub mod invoice_id;
pub mod invoice_line_input;
pub mod invoice_list;
pub mod invoice_marked_uncollectible_event;
pub mod invoice_paid_event;
pub mod invoice_payment;
pub mod invoice_payment_link;
pub mod invoice_ref;
pub mod invoice_status;
pub mod invoice_type;
pub mod invoice_voided_event;
pub mod invoices_duration;
pub mod invoicing;
pub mod invoicing_entity;
pub mod invoicing_entity_id;
pub mod invoicing_entity_list;
pub mod invoicing_input;
pub mod invoicing_patch;
pub mod issue_credit_note;
pub mod issued_license_response;
pub mod issued_status;
pub mod json_value;
pub mod last_set;
pub mod ledger_entry;
pub mod ledger_entry_id;
pub mod ledger_entry_list;
pub mod ledger_entry_type;
pub mod legacy_model;
pub mod level;
pub mod level_explain;
pub mod level_kind;
pub mod level_resource;
pub mod levels_model;
pub mod levels_more;
pub mod license;
pub mod license_condition;
pub mod license_delivery;
pub mod license_id;
pub mod license_list;
pub mod license_status;
pub mod licensing_endpoints;
pub mod limit_counted_by;
pub mod limit_feature;
pub mod limit_value;
pub mod line_billing;
pub mod line_credits;
pub mod line_kind;
pub mod listing;
pub mod listing_patch;
pub mod litellm_ingest_result;
pub mod litellm_rejection;
pub mod managed_quantity;
pub mod managed_quantity_id;
pub mod managed_quantity_list;
pub mod managed_quantity_ref;
pub mod mark_paid;
pub mod me_instance;
pub mod me_key;
pub mod me_key_kind;
pub mod me_license;
pub mod me_organization;
pub mod me_tenant;
pub mod metered_quantity;
pub mod metric;
pub mod metric_archived_event;
pub mod metric_created_event;
pub mod metric_fee_estimate;
pub mod metric_list;
pub mod metric_measure;
pub mod metric_ref;
pub mod metric_updated_event;
pub mod metric_usage;
pub mod minimum;
pub mod minimum_of_the_plan;
pub mod money;
pub mod months_duration;
pub mod named_offer;
pub mod named_ref;
pub mod never_reset;
pub mod new_invoice_status;
pub mod next_invoice_change;
pub mod no_minimum;
pub mod no_offer;
pub mod no_trial;
pub mod notice_waiver_input;
pub mod notify_customer;
pub mod number_value;
pub mod o_auth_app;
pub mod o_auth_app_id;
pub mod o_auth_app_list;
pub mod o_auth_app_secret;
pub mod off_value;
pub mod offer;
pub mod offer_add_on_grant;
pub mod offer_add_on_grant_input;
pub mod offer_applied_event;
pub mod offer_applied_event_data;
pub mod offer_credit_grant;
pub mod offer_credit_grant_input;
pub mod offer_discount_grant;
pub mod offer_discount_grant_input;
pub mod offer_eligibility;
pub mod offer_entitlement_grant;
pub mod offer_entitlement_grant_input;
pub mod offer_grant;
pub mod offer_grant_end_reason;
pub mod offer_grant_ended_event;
pub mod offer_grant_ended_event_data;
pub mod offer_grant_from;
pub mod offer_grant_id;
pub mod offer_grant_input;
pub mod offer_grant_source;
pub mod offer_grant_source_type;
pub mod offer_grant_window;
pub mod offer_grant_window_input;
pub mod offer_id;
pub mod offer_list;
pub mod offer_of_the_plan;
pub mod offer_once_per;
pub mod offer_ref;
pub mod offer_trial;
pub mod offer_trial_input;
pub mod offer_trial_patch;
pub mod offer_used_by;
pub mod offline_license;
pub mod on_decrease;
pub mod on_increase;
pub mod on_value;
pub mod onboarding_link;
pub mod onboarding_mode;
pub mod online_payment_methods;
pub mod option_input;
pub mod order;
pub mod organization_id;
pub mod origin;
pub mod otlp_traces;
pub mod otlp_traces_response;
pub mod override_ending_event_data;
pub mod own_grant;
pub mod owner_type;
pub mod package_model;
pub mod page_option;
pub mod payment_card;
pub mod payment_event_data;
pub mod payment_failed_event;
pub mod payment_method;
pub mod payment_method_list;
pub mod payment_method_option;
pub mod payment_method_option_list;
pub mod payment_method_setup;
pub mod payment_method_setup_input;
pub mod payment_method_setup_type;
pub mod payment_method_type;
pub mod payment_methods;
pub mod payment_reinstated_event;
pub mod payment_reversed_event;
pub mod payment_state;
pub mod payment_status;
pub mod payment_succeeded_event;
pub mod payment_transaction_id;
pub mod payment_type;
pub mod pending_quantity;
pub mod per_unit_model;
pub mod percentage_discount;
pub mod percentage_model;
pub mod phase;
pub mod phase_add_on;
pub mod phase_charge;
pub mod phase_credit;
pub mod phase_credit_input;
pub mod phase_discount;
pub mod phase_discount_input;
pub mod phase_entitlement;
pub mod phase_entitlement_input;
pub mod phase_input;
pub mod phase_minimum;
pub mod phase_minimum_amount_variant;
pub mod phase_minimum_ended_variant;
pub mod phase_minimum_kept_variant;
pub mod phase_new_product;
pub mod phase_plan;
pub mod phase_promotion;
pub mod phase_promotion_input;
pub mod phase_seat_floor;
pub mod plan;
pub mod plan_archived_event;
pub mod plan_catalog_offer;
pub mod plan_created_event;
pub mod plan_draft;
pub mod plan_entitlement_list;
pub mod plan_id;
pub mod plan_list;
pub mod plan_offer;
pub mod plan_offer_input;
pub mod plan_option;
pub mod plan_own_offer;
pub mod plan_phase;
pub mod plan_phases_input;
pub mod plan_published_event;
pub mod plan_ref;
pub mod plan_status;
pub mod plan_type;
pub mod plan_version;
pub mod plan_version_list;
pub mod plan_version_summary;
pub mod policy;
pub mod portal_access;
pub mod portal_actions;
pub mod portal_policy_id;
pub mod portal_scope;
pub mod portal_token;
pub mod presented_retention_offer;
pub mod preset;
pub mod preview_attribution;
pub mod preview_part;
pub mod previous_attributes;
pub mod price_change;
pub mod price_change_event_data;
pub mod price_change_line;
pub mod price_change_list;
pub mod price_component_id;
pub mod price_credit_unit;
pub mod price_id;
pub mod price_line_change;
pub mod price_model;
pub mod pricing_card;
pub mod pricing_page;
pub mod problem;
pub mod problem_code;
pub mod product;
pub mod product_archived_event;
pub mod product_created_event;
pub mod product_family;
pub mod product_family_id;
pub mod product_family_list;
pub mod product_family_ref;
pub mod product_id;
pub mod product_list;
pub mod product_ref;
pub mod product_updated_event;
pub mod projected_invoice;
pub mod projected_line;
pub mod projection_out;
pub mod put_resource;
pub mod quantity;
pub mod quantity_state;
pub mod quote;
pub mod quote_accepted_event;
pub mod quote_approval;
pub mod quote_cancelled_event;
pub mod quote_charge;
pub mod quote_charge_origin;
pub mod quote_conversion_failed_event;
pub mod quote_converted_event;
pub mod quote_countersigner;
pub mod quote_declined_event;
pub mod quote_event_data;
pub mod quote_expired_event;
pub mod quote_id;
pub mod quote_invoicing;
pub mod quote_invoicing_input;
pub mod quote_list;
pub mod quote_minimum_input;
pub mod quote_offer_grants;
pub mod quote_phase;
pub mod quote_recipient;
pub mod quote_recurring_total;
pub mod quote_section;
pub mod quote_sent_event;
pub mod quote_signature;
pub mod quote_signers;
pub mod quote_status;
pub mod quote_term;
pub mod quote_totals;
pub mod quote_trial;
pub mod quote_trial_at_end;
pub mod quoted_add_on;
pub mod rate;
pub mod rate_card;
pub mod rate_card_change;
pub mod rate_card_change_kind;
pub mod rate_card_change_list;
pub mod rate_card_id;
pub mod rate_card_list;
pub mod rate_card_model;
pub mod rate_card_summary;
pub mod rate_change;
pub mod rate_input;
pub mod rate_removal;
pub mod rates_set;
pub mod record_payment;
pub mod recurrence;
pub mod recurring_amount;
pub mod redeem_coupon;
pub mod refund_failed_event;
pub mod refund_input;
pub mod refund_issued_event;
pub mod refund_method;
pub mod refund_settled_event;
pub mod refund_status;
pub mod remaining_term_fee;
pub mod renewal_mode;
pub mod renewal_source;
pub mod renewal_term;
pub mod renewal_upcoming_event_data;
pub mod reorder_retention_reasons;
pub mod report_milestone;
pub mod report_usage;
pub mod reported_milestone;
pub mod request_add_on;
pub mod request_feature;
pub mod request_plan;
pub mod request_product;
pub mod requested_add_on;
pub mod requested_feature;
pub mod requested_plan;
pub mod requested_product;
pub mod reset;
pub mod resource;
pub mod resource_id;
pub mod resource_list;
pub mod resource_name;
pub mod resource_ref;
pub mod resource_type;
pub mod resource_type_attribution;
pub mod resource_type_id;
pub mod resource_type_list;
pub mod resource_type_ref;
pub mod retention_contact_requested_event;
pub mod retention_contact_requested_event_data;
pub mod retention_offer;
pub mod retention_offer_accepted;
pub mod retention_offer_definition;
pub mod retention_offer_id;
pub mod retention_offer_kind;
pub mod retention_offer_kind_input;
pub mod retention_offer_list;
pub mod retention_outcome;
pub mod retention_reason;
pub mod retention_reason_id;
pub mod retention_reason_list;
pub mod retention_session_completed_event;
pub mod retention_session_completed_event_data;
pub mod retention_session_id;
pub mod retention_settings;
pub mod reversal_kind;
pub mod reverse_payment;
pub mod revoke_license;
pub mod rollout;
pub mod rollout_contract_cap;
pub mod rollout_counts;
pub mod rollout_customers_input;
pub mod rollout_kind;
pub mod rollout_list;
pub mod rollout_negotiated_prices;
pub mod rollout_review;
pub mod rollout_review_default;
pub mod rollout_sales_led;
pub mod rollout_segment;
pub mod rollout_segment_reason;
pub mod rollout_settings;
pub mod rollout_settings_input;
pub mod rollout_status;
pub mod rollout_subscription;
pub mod rollout_subscription_list;
pub mod rollout_subscription_status;
pub mod rollout_total;
pub mod rollout_track;
pub mod rollover;
pub mod rounding;
pub mod schedule_rollout;
pub mod scheduled_change;
pub mod scheduled_change_list;
pub mod scheduled_change_type;
pub mod scheduled_event_id;
pub mod seat_activation;
pub mod section_placement;
pub mod segment_context;
pub mod segment_track_event;
pub mod send_quote;
pub mod sent_quote;
pub mod set_rates;
pub mod shipping_address;
pub mod sign_offline_license;
pub mod signature_level;
pub mod signer_role;
pub mod signing_key;
pub mod signing_key_status;
pub mod signing_keys;
pub mod signing_link;
pub mod signing_role;
pub mod signup_input;
pub mod sliding_window_reset;
pub mod snapshot_resource;
pub mod spend_limit;
pub mod spend_limit_action;
pub mod spend_limit_alert_event_data;
pub mod spend_limit_cleared_event;
pub mod spend_limit_id;
pub mod spend_limit_list;
pub mod spend_limit_reached;
pub mod spend_limit_reached_event;
pub mod spend_limit_set_by;
pub mod spend_limit_status;
pub mod spend_limit_threshold_reached_event;
pub mod sub_line;
pub mod sub_line_tier;
pub mod subscribed_add_on;
pub mod subscription;
pub mod subscription_add_on_grant;
pub mod subscription_add_on_id;
pub mod subscription_cancelled_event;
pub mod subscription_charge;
pub mod subscription_checkout;
pub mod subscription_created_event;
pub mod subscription_credit;
pub mod subscription_credit_grant;
pub mod subscription_discount_grant;
pub mod subscription_ended_event;
pub mod subscription_entitlement;
pub mod subscription_entitlement_grant;
pub mod subscription_entitlement_list;
pub mod subscription_grant;
pub mod subscription_grant_status;
pub mod subscription_id;
pub mod subscription_list;
pub mod subscription_minimum_input;
pub mod subscription_offer_input;
pub mod subscription_phase_id;
pub mod subscription_portal;
pub mod subscription_portal_input;
pub mod subscription_price_change_applied_event;
pub mod subscription_price_change_scheduled_event;
pub mod subscription_price_change_withdrawn_event;
pub mod subscription_price_component_id;
pub mod subscription_ref;
pub mod subscription_renewal_upcoming_event;
pub mod subscription_status;
pub mod subscription_summary;
pub mod subscription_trial;
pub mod subscription_trial_ended_event;
pub mod subscription_trial_ending_soon_event;
pub mod subscription_trial_input;
pub mod subscription_updated_event;
pub mod switch_without_payment_method;
pub mod switch_without_payment_method_input;
pub mod tax_exemption;
pub mod tax_status;
pub mod tenant;
pub mod tenant_environment;
pub mod tenant_id;
pub mod term;
pub mod term_cancellation;
pub mod term_input;
pub mod termination_fee;
pub mod text_value;
pub mod tier;
pub mod tier_mode;
pub mod timeline;
pub mod timeline_change_effect;
pub mod timeline_edit;
pub mod timeline_effect;
pub mod timeline_entry;
pub mod timeline_invoice;
pub mod timeline_item_id;
pub mod timeline_op;
pub mod timeline_op_add_add_on_variant;
pub mod timeline_op_add_discount_variant;
pub mod timeline_op_remove_variant;
pub mod timeline_op_set_phases_variant;
pub mod timeline_op_set_term_variant;
pub mod timeline_owner_type;
pub mod timeline_preview;
pub mod timing;
pub mod top_up;
pub mod top_up_collection;
pub mod top_up_status;
pub mod trial_at_end;
pub mod trial_at_end_input;
pub mod trial_awaits_decision;
pub mod trial_cancels;
pub mod trial_converts;
pub mod trial_end_preview;
pub mod trial_ended_event_data;
pub mod trial_ending_event_data;
pub mod trial_list_param;
pub mod trial_missing_payment_method;
pub mod trial_missing_payment_method_input;
pub mod trial_payment_method;
pub mod trial_status;
pub mod trial_switches;
pub mod trial_switches_input;
pub mod unattributed_metric_usage;
pub mod unattributed_usage;
pub mod unit;
pub mod unit_conversion;
pub mod unit_price;
pub mod unlimited_value;
pub mod unmatched;
pub mod until_billing_starts_duration;
pub mod upcoming_credit;
pub mod upcoming_invoice;
pub mod upcoming_invoice_change;
pub mod update_add_on;
pub mod update_coupon;
pub mod update_credit_note;
pub mod update_credit_unit;
pub mod update_custom_property_definition;
pub mod update_customer;
pub mod update_entitlement_override;
pub mod update_feature;
pub mod update_feature_type;
pub mod update_invoice;
pub mod update_managed_quantity;
pub mod update_metric;
pub mod update_offer;
pub mod update_plan;
pub mod update_plan_entitlement;
pub mod update_product;
pub mod update_product_family;
pub mod update_rate_card;
pub mod update_resource_type;
pub mod update_retention_offer;
pub mod update_retention_reason;
pub mod update_retention_settings;
pub mod update_spend_limit;
pub mod update_subscription;
pub mod update_tenant;
pub mod update_wallet;
pub mod update_webhook_endpoint;
pub mod usage_amount;
pub mod usage_at_zero;
pub mod usage_costs;
pub mod usage_estimate;
pub mod usage_event;
pub mod usage_event_list;
pub mod usage_group;
pub mod usage_report;
pub mod usage_source;
pub mod usage_window;
pub mod value_feature;
pub mod vat_number_status;
pub mod version_add_on;
pub mod version_status;
pub mod void_event;
pub mod volume_agreement_id;
pub mod volume_agreement_ref;
pub mod volume_model;
pub mod wallet;
pub mod wallet_auto_top_up_cap_reached_event;
pub mod wallet_auto_top_up_consent_changed_event;
pub mod wallet_auto_top_up_failed_event;
pub mod wallet_auto_top_up_suspended_event;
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
pub mod wallet_list;
pub mod wallet_recovered_event;
pub mod wallet_recovered_event_data;
pub mod webhook_delivery;
pub mod webhook_delivery_id;
pub mod webhook_delivery_list;
pub mod webhook_endpoint;
pub mod webhook_endpoint_id;
pub mod webhook_endpoint_list;
pub mod webhook_event;
pub mod webhook_event_list;
pub mod webhook_header;
pub mod webhook_header_input;
pub mod webhook_secret;
pub mod when;
pub mod when_type;
pub use self::{
    accept_feature_request::AcceptFeatureRequest, accept_quote::AcceptQuote,
    acquisition::Acquisition, acquisition_motion::AcquisitionMotion, activation::Activation,
    activation_code::ActivationCode, actor_kind::ActorKind, add_on::AddOn,
    add_on_changes::AddOnChanges, add_on_end::AddOnEnd, add_on_end_input::AddOnEndInput,
    add_on_id::AddOnId, add_on_kept::AddOnKept, add_on_list::AddOnList,
    add_on_override::AddOnOverride, add_on_purchase::AddOnPurchase, add_on_ref::AddOnRef,
    add_on_removed::AddOnRemoved, addon_archived_event::AddonArchivedEvent,
    addon_created_event::AddonCreatedEvent, addon_updated_event::AddonUpdatedEvent,
    address::Address, adoption_account::AdoptionAccount,
    adoption_account_list::AdoptionAccountList, adoption_milestone::AdoptionMilestone,
    after_trial::AfterTrial, aggregation::Aggregation, alert_id::AlertId,
    alert_period::AlertPeriod, alert_triggered_event::AlertTriggeredEvent,
    alert_triggered_event_data::AlertTriggeredEventData, amend_event::AmendEvent,
    amend_subscription::AmendSubscription, amendment_summary::AmendmentSummary,
    amounts_in::AmountsIn, api_token_id::ApiTokenId, app_count::AppCount,
    app_count_explain::AppCountExplain, applied_coupon::AppliedCoupon,
    applied_coupon_id::AppliedCouponId, applied_coupon_status::AppliedCouponStatus,
    applies_to::AppliesTo, apply_offer::ApplyOffer, at_limit::AtLimit, at_zero::AtZero,
    attributed_to::AttributedTo, attribution_preview::AttributionPreview, auto_top_up::AutoTopUp,
    auto_top_up_cap_reached_event_data::AutoTopUpCapReachedEventData,
    auto_top_up_consent_changed_event_data::AutoTopUpConsentChangedEventData,
    auto_top_up_failed_event_data::AutoTopUpFailedEventData, auto_top_up_input::AutoTopUpInput,
    auto_top_up_method::AutoTopUpMethod, auto_top_up_status::AutoTopUpStatus,
    await_payment::AwaitPayment, bank_transfer_payment::BankTransferPayment,
    billable_metric_id::BillableMetricId, billed_first::BilledFirst, billing::Billing,
    billing_cycle_reset::BillingCycleReset, boolean_feature::BooleanFeature, cadence::Cadence,
    calendar_reset::CalendarReset, caller::Caller, cancel_quote::CancelQuote,
    cancel_rollout::CancelRollout, cancel_subscription::CancelSubscription,
    cancel_without_payment_method::CancelWithoutPaymentMethod,
    cancellable_anytime::CancellableAnytime, cancellable_at_term_end::CancellableAtTermEnd,
    cancellable_with_fee::CancellableWithFee, cancellation::Cancellation,
    cancellation_confirmed::CancellationConfirmed, cancellation_reason::CancellationReason,
    cancellation_reason_input::CancellationReasonInput,
    cancellation_reason_recorded::CancellationReasonRecorded,
    cancellation_session::CancellationSession, card_extra::CardExtra, card_level::CardLevel,
    card_levels::CardLevels, card_price::CardPrice, catalog_key::CatalogKey,
    catalog_ref_input::CatalogRefInput, change_actor::ChangeActor, change_checkout::ChangeCheckout,
    change_checkout_input::ChangeCheckoutInput, change_level::ChangeLevel, change_plan::ChangePlan,
    change_preview::ChangePreview, change_quantity::ChangeQuantity, change_result::ChangeResult,
    change_status::ChangeStatus, charge::Charge, charge_changes::ChargeChanges,
    charge_origin::ChargeOrigin, charge_override::ChargeOverride, charge_price::ChargePrice,
    check_coupon::CheckCoupon, check_entitlement::CheckEntitlement, check_hint::CheckHint,
    check_level::CheckLevel, check_reason::CheckReason, check_reason_type::CheckReasonType,
    checkout_add_on::CheckoutAddOn, checkout_invoicing::CheckoutInvoicing,
    checkout_kind::CheckoutKind,
    checkout_payment_kept_as_credit_event_data::CheckoutPaymentKeptAsCreditEventData,
    checkout_session::CheckoutSession, checkout_session_id::CheckoutSessionId,
    checkout_session_list::CheckoutSessionList,
    checkout_session_payment_kept_as_credit_event::CheckoutSessionPaymentKeptAsCreditEvent,
    checkout_status::CheckoutStatus, connected_account::ConnectedAccount,
    connected_account_id::ConnectedAccountId, connected_account_list::ConnectedAccountList,
    connection_status::ConnectionStatus, connection_type::ConnectionType,
    contract_charge::ContractCharge, contract_charge_type::ContractChargeType,
    contract_value::ContractValue, contribution::Contribution, conversion_error::ConversionError,
    convert_without_payment_method::ConvertWithoutPaymentMethod, cost_bucket::CostBucket,
    cost_input::CostInput, country_code::CountryCode, coupon::Coupon,
    coupon_applies_to::CouponAppliesTo, coupon_applies_to_patch::CouponAppliesToPatch,
    coupon_archived_event::CouponArchivedEvent, coupon_charge_kind::CouponChargeKind,
    coupon_check::CouponCheck, coupon_created_event::CouponCreatedEvent,
    coupon_discount::CouponDiscount, coupon_eligibility::CouponEligibility, coupon_id::CouponId,
    coupon_list::CouponList, coupon_property_match::CouponPropertyMatch, coupon_ref::CouponRef,
    coupon_refusal::CouponRefusal, coupon_refusal_code::CouponRefusalCode,
    coupon_refusal_reason::CouponRefusalReason, coupon_status::CouponStatus,
    coupon_updated_event::CouponUpdatedEvent, create_add_on::CreateAddOn,
    create_charges::CreateCharges, create_checkout_session::CreateCheckoutSession,
    create_connected_account::CreateConnectedAccount, create_coupon::CreateCoupon,
    create_credit_grant::CreateCreditGrant, create_credit_unit::CreateCreditUnit,
    create_custom_property_definition::CreateCustomPropertyDefinition,
    create_customer::CreateCustomer, create_entitlement_override::CreateEntitlementOverride,
    create_feature::CreateFeature, create_feature_request::CreateFeatureRequest,
    create_feature_request_item::CreateFeatureRequestItem, create_invoice::CreateInvoice,
    create_license::CreateLicense, create_managed_quantity::CreateManagedQuantity,
    create_metric::CreateMetric, create_o_auth_app::CreateOAuthApp, create_offer::CreateOffer,
    create_onboarding_link::CreateOnboardingLink, create_phase::CreatePhase,
    create_plan::CreatePlan, create_plan_entitlement::CreatePlanEntitlement,
    create_portal_token::CreatePortalToken, create_product::CreateProduct,
    create_product_family::CreateProductFamily, create_quote::CreateQuote,
    create_rate_card::CreateRateCard, create_resource_type::CreateResourceType,
    create_retention_offer::CreateRetentionOffer, create_retention_reason::CreateRetentionReason,
    create_rollout::CreateRollout, create_spend_limit::CreateSpendLimit,
    create_subscription::CreateSubscription, create_subscription_add_on::CreateSubscriptionAddOn,
    create_top_up::CreateTopUp, create_webhook_endpoint::CreateWebhookEndpoint,
    created_connected_account::CreatedConnectedAccount, created_o_auth_app::CreatedOAuthApp,
    created_webhook_endpoint::CreatedWebhookEndpoint, credit_balance_explain::CreditBalanceExplain,
    credit_discount::CreditDiscount, credit_grant::CreditGrant,
    credit_grant_expired_event::CreditGrantExpiredEvent,
    credit_grant_expired_event_data::CreditGrantExpiredEventData, credit_grant_id::CreditGrantId,
    credit_grant_updated_event::CreditGrantUpdatedEvent,
    credit_grant_updated_event_data::CreditGrantUpdatedEventData, credit_note::CreditNote,
    credit_note_created_event::CreditNoteCreatedEvent,
    credit_note_finalized_event::CreditNoteFinalizedEvent, credit_note_id::CreditNoteId,
    credit_note_list::CreditNoteList, credit_note_origin::CreditNoteOrigin,
    credit_note_ref::CreditNoteRef, credit_note_status::CreditNoteStatus,
    credit_note_type::CreditNoteType, credit_note_voided_event::CreditNoteVoidedEvent,
    credit_overage_price::CreditOveragePrice, credit_rule::CreditRule, credit_scope::CreditScope,
    credit_unit::CreditUnit, credit_unit_id::CreditUnitId, credit_unit_list::CreditUnitList,
    credit_unit_ref::CreditUnitRef, credited_line::CreditedLine,
    credited_sub_line::CreditedSubLine, credits_locked::CreditsLocked,
    current_period::CurrentPeriod, custom_card_price::CustomCardPrice,
    custom_minimum::CustomMinimum, custom_property_config::CustomPropertyConfig,
    custom_property_definition::CustomPropertyDefinition,
    custom_property_definition_id::CustomPropertyDefinitionId,
    custom_property_definition_list::CustomPropertyDefinitionList,
    custom_property_entity::CustomPropertyEntity, custom_property_option::CustomPropertyOption,
    custom_property_type::CustomPropertyType, custom_tax_rate::CustomTaxRate,
    custom_trial::CustomTrial, customer::Customer, customer_actions::CustomerActions,
    customer_adoption::CustomerAdoption, customer_attribution::CustomerAttribution,
    customer_created_event::CustomerCreatedEvent, customer_credit_grant::CustomerCreditGrant,
    customer_credit_grant_list::CustomerCreditGrantList, customer_entitlement::CustomerEntitlement,
    customer_entitlement_read::CustomerEntitlementRead, customer_id::CustomerId,
    customer_invoicing::CustomerInvoicing, customer_invoicing_input::CustomerInvoicingInput,
    customer_kind::CustomerKind, customer_list::CustomerList,
    customer_payment_method_id::CustomerPaymentMethodId, customer_ref::CustomerRef,
    customer_signal_escalated_event::CustomerSignalEscalatedEvent,
    customer_signal_event_data::CustomerSignalEventData,
    customer_signal_raised_event::CustomerSignalRaisedEvent,
    customer_signal_resolved_event::CustomerSignalResolvedEvent,
    customer_signal_summary::CustomerSignalSummary, customer_tax::CustomerTax,
    customer_tax_input::CustomerTaxInput, customer_updated_event::CustomerUpdatedEvent,
    dated_add_on::DatedAddOn, dated_discount::DatedDiscount, dates::Dates,
    days_duration::DaysDuration, deciding_candidate::DecidingCandidate,
    decline_feature_request::DeclineFeatureRequest, default_reach::DefaultReach,
    deleted_invoice::DeletedInvoice, delivery_status::DeliveryStatus, denomination::Denomination,
    denomination_input::DenominationInput, dimension_rate::DimensionRate,
    dimension_rates_model::DimensionRatesModel, direction::Direction,
    disabled_reason::DisabledReason, discard_reason::DiscardReason, discount_value::DiscountValue,
    document::Document, document_coupon::DocumentCoupon, document_customer::DocumentCustomer,
    document_files::DocumentFiles, document_line::DocumentLine, document_tax::DocumentTax,
    document_type::DocumentType, dunning_status::DunningStatus, duplicate_quote::DuplicateQuote,
    duration_input::DurationInput, duration_model::DurationModel, dynamic_model::DynamicModel,
    e_invoicing_status::EInvoicingStatus, early_termination::EarlyTermination, edition::Edition,
    electronic_address::ElectronicAddress, end_term_early_input::EndTermEarlyInput,
    entitlement::Entitlement, entitlement_alert_event_data::EntitlementAlertEventData,
    entitlement_check::EntitlementCheck, entitlement_effect::EntitlementEffect,
    entitlement_history::EntitlementHistory, entitlement_id::EntitlementId,
    entitlement_input::EntitlementInput, entitlement_level::EntitlementLevel,
    entitlement_limit_reached_event::EntitlementLimitReachedEvent,
    entitlement_override_ended_event::EntitlementOverrideEndedEvent,
    entitlement_override_ending_soon_event::EntitlementOverrideEndingSoonEvent,
    entitlement_override_list::EntitlementOverrideList, entitlement_owner::EntitlementOwner,
    entitlement_snapshot::EntitlementSnapshot, entitlement_tier::EntitlementTier,
    entitlement_usage_threshold_reached_event::EntitlementUsageThresholdReachedEvent,
    entitlement_value::EntitlementValue, entity_activity_id::EntityActivityId,
    estimate_usage::EstimateUsage, event_actor::EventActor, event_actor_type::EventActorType,
    event_change::EventChange, event_cost::EventCost, event_id::EventId,
    event_property_value::EventPropertyValue, event_type::EventType, expiry::Expiry,
    expiry_unit::ExpiryUnit, extend_trial::ExtendTrial, external_payment::ExternalPayment,
    extra_kind::ExtraKind, feature::Feature, feature_id::FeatureId, feature_kind::FeatureKind,
    feature_list::FeatureList, feature_ref::FeatureRef, feature_request::FeatureRequest,
    feature_request_created_event::FeatureRequestCreatedEvent,
    feature_request_grant_input::FeatureRequestGrantInput,
    feature_request_item::FeatureRequestItem, feature_request_list::FeatureRequestList,
    feature_request_resolved_event::FeatureRequestResolvedEvent,
    feature_request_source::FeatureRequestSource, feature_request_status::FeatureRequestStatus,
    feature_status::FeatureStatus, feature_type::FeatureType, feature_value_type::FeatureValueType,
    field_error::FieldError, field_error_code::FieldErrorCode, filter::Filter, filter_op::FilterOp,
    first_charge_estimate::FirstChargeEstimate, fixed_discount::FixedDiscount,
    fixed_quantity::FixedQuantity, fixed_termination_fee::FixedTerminationFee,
    fixed_window_reset::FixedWindowReset, flat_model::FlatModel, forever_duration::ForeverDuration,
    get_plan_version::GetPlanVersion, graduated_model::GraduatedModel, grant_dates::GrantDates,
    grant_kind::GrantKind, grant_lapse_reason::GrantLapseReason, grant_source::GrantSource,
    grant_status::GrantStatus, grant_type::GrantType, granted_credit_amount::GrantedCreditAmount,
    granted_credits::GrantedCredits, granularity::Granularity, included_by::IncludedBy,
    ingest_event::IngestEvent, ingest_events::IngestEvents,
    ingest_events_result::IngestEventsResult, ingest_rejection::IngestRejection,
    ingest_segment_events_customer::IngestSegmentEventsCustomer, invitation::Invitation,
    invoice::Invoice, invoice_accounting_pdf_generated_event::InvoiceAccountingPdfGeneratedEvent,
    invoice_closed_event::InvoiceClosedEvent, invoice_consolidated_event::InvoiceConsolidatedEvent,
    invoice_created_event::InvoiceCreatedEvent, invoice_deleted_event::InvoiceDeletedEvent,
    invoice_finalize_failed_event::InvoiceFinalizeFailedEvent,
    invoice_finalize_failed_event_data::InvoiceFinalizeFailedEventData,
    invoice_finalize_failure_reason::InvoiceFinalizeFailureReason,
    invoice_finalized_event::InvoiceFinalizedEvent, invoice_id::InvoiceId,
    invoice_line_input::InvoiceLineInput, invoice_list::InvoiceList,
    invoice_marked_uncollectible_event::InvoiceMarkedUncollectibleEvent,
    invoice_paid_event::InvoicePaidEvent, invoice_payment::InvoicePayment,
    invoice_payment_link::InvoicePaymentLink, invoice_ref::InvoiceRef,
    invoice_status::InvoiceStatus, invoice_type::InvoiceType,
    invoice_voided_event::InvoiceVoidedEvent, invoices_duration::InvoicesDuration,
    invoicing::Invoicing, invoicing_entity::InvoicingEntity,
    invoicing_entity_id::InvoicingEntityId, invoicing_entity_list::InvoicingEntityList,
    invoicing_input::InvoicingInput, invoicing_patch::InvoicingPatch,
    issue_credit_note::IssueCreditNote, issued_license_response::IssuedLicenseResponse,
    issued_status::IssuedStatus, json_value::JsonValue, last_set::LastSet,
    ledger_entry::LedgerEntry, ledger_entry_id::LedgerEntryId, ledger_entry_list::LedgerEntryList,
    ledger_entry_type::LedgerEntryType, legacy_model::LegacyModel, level::Level,
    level_explain::LevelExplain, level_kind::LevelKind, level_resource::LevelResource,
    levels_model::LevelsModel, levels_more::LevelsMore, license::License,
    license_condition::LicenseCondition, license_delivery::LicenseDelivery, license_id::LicenseId,
    license_list::LicenseList, license_status::LicenseStatus,
    licensing_endpoints::LicensingEndpoints, limit_counted_by::LimitCountedBy,
    limit_feature::LimitFeature, limit_value::LimitValue, line_billing::LineBilling,
    line_credits::LineCredits, line_kind::LineKind, listing::Listing, listing_patch::ListingPatch,
    litellm_ingest_result::LitellmIngestResult, litellm_rejection::LitellmRejection,
    managed_quantity::ManagedQuantity, managed_quantity_id::ManagedQuantityId,
    managed_quantity_list::ManagedQuantityList, managed_quantity_ref::ManagedQuantityRef,
    mark_paid::MarkPaid, me_instance::MeInstance, me_key::MeKey, me_key_kind::MeKeyKind,
    me_license::MeLicense, me_organization::MeOrganization, me_tenant::MeTenant,
    metered_quantity::MeteredQuantity, metric::Metric, metric_archived_event::MetricArchivedEvent,
    metric_created_event::MetricCreatedEvent, metric_fee_estimate::MetricFeeEstimate,
    metric_list::MetricList, metric_measure::MetricMeasure, metric_ref::MetricRef,
    metric_updated_event::MetricUpdatedEvent, metric_usage::MetricUsage, minimum::Minimum,
    minimum_of_the_plan::MinimumOfThePlan, money::Money, months_duration::MonthsDuration,
    named_offer::NamedOffer, named_ref::NamedRef, never_reset::NeverReset,
    new_invoice_status::NewInvoiceStatus, next_invoice_change::NextInvoiceChange,
    no_minimum::NoMinimum, no_offer::NoOffer, no_trial::NoTrial,
    notice_waiver_input::NoticeWaiverInput, notify_customer::NotifyCustomer,
    number_value::NumberValue, o_auth_app::OAuthApp, o_auth_app_id::OAuthAppId,
    o_auth_app_list::OAuthAppList, o_auth_app_secret::OAuthAppSecret, off_value::OffValue,
    offer::Offer, offer_add_on_grant::OfferAddOnGrant,
    offer_add_on_grant_input::OfferAddOnGrantInput, offer_applied_event::OfferAppliedEvent,
    offer_applied_event_data::OfferAppliedEventData, offer_credit_grant::OfferCreditGrant,
    offer_credit_grant_input::OfferCreditGrantInput, offer_discount_grant::OfferDiscountGrant,
    offer_discount_grant_input::OfferDiscountGrantInput, offer_eligibility::OfferEligibility,
    offer_entitlement_grant::OfferEntitlementGrant,
    offer_entitlement_grant_input::OfferEntitlementGrantInput, offer_grant::OfferGrant,
    offer_grant_end_reason::OfferGrantEndReason, offer_grant_ended_event::OfferGrantEndedEvent,
    offer_grant_ended_event_data::OfferGrantEndedEventData, offer_grant_from::OfferGrantFrom,
    offer_grant_id::OfferGrantId, offer_grant_input::OfferGrantInput,
    offer_grant_source::OfferGrantSource, offer_grant_source_type::OfferGrantSourceType,
    offer_grant_window::OfferGrantWindow, offer_grant_window_input::OfferGrantWindowInput,
    offer_id::OfferId, offer_list::OfferList, offer_of_the_plan::OfferOfThePlan,
    offer_once_per::OfferOncePer, offer_ref::OfferRef, offer_trial::OfferTrial,
    offer_trial_input::OfferTrialInput, offer_trial_patch::OfferTrialPatch,
    offer_used_by::OfferUsedBy, offline_license::OfflineLicense, on_decrease::OnDecrease,
    on_increase::OnIncrease, on_value::OnValue, onboarding_link::OnboardingLink,
    onboarding_mode::OnboardingMode, online_payment_methods::OnlinePaymentMethods,
    option_input::OptionInput, order::Order, organization_id::OrganizationId, origin::Origin,
    otlp_traces::OtlpTraces, otlp_traces_response::OtlpTracesResponse,
    override_ending_event_data::OverrideEndingEventData, own_grant::OwnGrant,
    owner_type::OwnerType, package_model::PackageModel, page_option::PageOption,
    payment_card::PaymentCard, payment_event_data::PaymentEventData,
    payment_failed_event::PaymentFailedEvent, payment_method::PaymentMethod,
    payment_method_list::PaymentMethodList, payment_method_option::PaymentMethodOption,
    payment_method_option_list::PaymentMethodOptionList, payment_method_setup::PaymentMethodSetup,
    payment_method_setup_input::PaymentMethodSetupInput,
    payment_method_setup_type::PaymentMethodSetupType, payment_method_type::PaymentMethodType,
    payment_methods::PaymentMethods, payment_reinstated_event::PaymentReinstatedEvent,
    payment_reversed_event::PaymentReversedEvent, payment_state::PaymentState,
    payment_status::PaymentStatus, payment_succeeded_event::PaymentSucceededEvent,
    payment_transaction_id::PaymentTransactionId, payment_type::PaymentType,
    pending_quantity::PendingQuantity, per_unit_model::PerUnitModel,
    percentage_discount::PercentageDiscount, percentage_model::PercentageModel, phase::Phase,
    phase_add_on::PhaseAddOn, phase_charge::PhaseCharge, phase_credit::PhaseCredit,
    phase_credit_input::PhaseCreditInput, phase_discount::PhaseDiscount,
    phase_discount_input::PhaseDiscountInput, phase_entitlement::PhaseEntitlement,
    phase_entitlement_input::PhaseEntitlementInput, phase_input::PhaseInput,
    phase_minimum::PhaseMinimum, phase_minimum_amount_variant::PhaseMinimumAmountVariant,
    phase_minimum_ended_variant::PhaseMinimumEndedVariant,
    phase_minimum_kept_variant::PhaseMinimumKeptVariant, phase_new_product::PhaseNewProduct,
    phase_plan::PhasePlan, phase_promotion::PhasePromotion,
    phase_promotion_input::PhasePromotionInput, phase_seat_floor::PhaseSeatFloor, plan::Plan,
    plan_archived_event::PlanArchivedEvent, plan_catalog_offer::PlanCatalogOffer,
    plan_created_event::PlanCreatedEvent, plan_draft::PlanDraft,
    plan_entitlement_list::PlanEntitlementList, plan_id::PlanId, plan_list::PlanList,
    plan_offer::PlanOffer, plan_offer_input::PlanOfferInput, plan_option::PlanOption,
    plan_own_offer::PlanOwnOffer, plan_phase::PlanPhase, plan_phases_input::PlanPhasesInput,
    plan_published_event::PlanPublishedEvent, plan_ref::PlanRef, plan_status::PlanStatus,
    plan_type::PlanType, plan_version::PlanVersion, plan_version_list::PlanVersionList,
    plan_version_summary::PlanVersionSummary, policy::Policy, portal_access::PortalAccess,
    portal_actions::PortalActions, portal_policy_id::PortalPolicyId, portal_scope::PortalScope,
    portal_token::PortalToken, presented_retention_offer::PresentedRetentionOffer, preset::Preset,
    preview_attribution::PreviewAttribution, preview_part::PreviewPart,
    previous_attributes::PreviousAttributes, price_change::PriceChange,
    price_change_event_data::PriceChangeEventData, price_change_line::PriceChangeLine,
    price_change_list::PriceChangeList, price_component_id::PriceComponentId,
    price_credit_unit::PriceCreditUnit, price_id::PriceId, price_line_change::PriceLineChange,
    price_model::PriceModel, pricing_card::PricingCard, pricing_page::PricingPage,
    problem::Problem, problem_code::ProblemCode, product::Product,
    product_archived_event::ProductArchivedEvent, product_created_event::ProductCreatedEvent,
    product_family::ProductFamily, product_family_id::ProductFamilyId,
    product_family_list::ProductFamilyList, product_family_ref::ProductFamilyRef,
    product_id::ProductId, product_list::ProductList, product_ref::ProductRef,
    product_updated_event::ProductUpdatedEvent, projected_invoice::ProjectedInvoice,
    projected_line::ProjectedLine, projection_out::ProjectionOut, put_resource::PutResource,
    quantity::Quantity, quantity_state::QuantityState, quote::Quote,
    quote_accepted_event::QuoteAcceptedEvent, quote_approval::QuoteApproval,
    quote_cancelled_event::QuoteCancelledEvent, quote_charge::QuoteCharge,
    quote_charge_origin::QuoteChargeOrigin,
    quote_conversion_failed_event::QuoteConversionFailedEvent,
    quote_converted_event::QuoteConvertedEvent, quote_countersigner::QuoteCountersigner,
    quote_declined_event::QuoteDeclinedEvent, quote_event_data::QuoteEventData,
    quote_expired_event::QuoteExpiredEvent, quote_id::QuoteId, quote_invoicing::QuoteInvoicing,
    quote_invoicing_input::QuoteInvoicingInput, quote_list::QuoteList,
    quote_minimum_input::QuoteMinimumInput, quote_offer_grants::QuoteOfferGrants,
    quote_phase::QuotePhase, quote_recipient::QuoteRecipient,
    quote_recurring_total::QuoteRecurringTotal, quote_section::QuoteSection,
    quote_sent_event::QuoteSentEvent, quote_signature::QuoteSignature, quote_signers::QuoteSigners,
    quote_status::QuoteStatus, quote_term::QuoteTerm, quote_totals::QuoteTotals,
    quote_trial::QuoteTrial, quote_trial_at_end::QuoteTrialAtEnd, quoted_add_on::QuotedAddOn,
    rate::Rate, rate_card::RateCard, rate_card_change::RateCardChange,
    rate_card_change_kind::RateCardChangeKind, rate_card_change_list::RateCardChangeList,
    rate_card_id::RateCardId, rate_card_list::RateCardList, rate_card_model::RateCardModel,
    rate_card_summary::RateCardSummary, rate_change::RateChange, rate_input::RateInput,
    rate_removal::RateRemoval, rates_set::RatesSet, record_payment::RecordPayment,
    recurrence::Recurrence, recurring_amount::RecurringAmount, redeem_coupon::RedeemCoupon,
    refund_failed_event::RefundFailedEvent, refund_input::RefundInput,
    refund_issued_event::RefundIssuedEvent, refund_method::RefundMethod,
    refund_settled_event::RefundSettledEvent, refund_status::RefundStatus,
    remaining_term_fee::RemainingTermFee, renewal_mode::RenewalMode, renewal_source::RenewalSource,
    renewal_term::RenewalTerm, renewal_upcoming_event_data::RenewalUpcomingEventData,
    reorder_retention_reasons::ReorderRetentionReasons, report_milestone::ReportMilestone,
    report_usage::ReportUsage, reported_milestone::ReportedMilestone, request_add_on::RequestAddOn,
    request_feature::RequestFeature, request_plan::RequestPlan, request_product::RequestProduct,
    requested_add_on::RequestedAddOn, requested_feature::RequestedFeature,
    requested_plan::RequestedPlan, requested_product::RequestedProduct, reset::Reset,
    resource::Resource, resource_id::ResourceId, resource_list::ResourceList,
    resource_name::ResourceName, resource_ref::ResourceRef, resource_type::ResourceType,
    resource_type_attribution::ResourceTypeAttribution, resource_type_id::ResourceTypeId,
    resource_type_list::ResourceTypeList, resource_type_ref::ResourceTypeRef,
    retention_contact_requested_event::RetentionContactRequestedEvent,
    retention_contact_requested_event_data::RetentionContactRequestedEventData,
    retention_offer::RetentionOffer, retention_offer_accepted::RetentionOfferAccepted,
    retention_offer_definition::RetentionOfferDefinition, retention_offer_id::RetentionOfferId,
    retention_offer_kind::RetentionOfferKind, retention_offer_kind_input::RetentionOfferKindInput,
    retention_offer_list::RetentionOfferList, retention_outcome::RetentionOutcome,
    retention_reason::RetentionReason, retention_reason_id::RetentionReasonId,
    retention_reason_list::RetentionReasonList,
    retention_session_completed_event::RetentionSessionCompletedEvent,
    retention_session_completed_event_data::RetentionSessionCompletedEventData,
    retention_session_id::RetentionSessionId, retention_settings::RetentionSettings,
    reversal_kind::ReversalKind, reverse_payment::ReversePayment, revoke_license::RevokeLicense,
    rollout::Rollout, rollout_contract_cap::RolloutContractCap, rollout_counts::RolloutCounts,
    rollout_customers_input::RolloutCustomersInput, rollout_kind::RolloutKind,
    rollout_list::RolloutList, rollout_negotiated_prices::RolloutNegotiatedPrices,
    rollout_review::RolloutReview, rollout_review_default::RolloutReviewDefault,
    rollout_sales_led::RolloutSalesLed, rollout_segment::RolloutSegment,
    rollout_segment_reason::RolloutSegmentReason, rollout_settings::RolloutSettings,
    rollout_settings_input::RolloutSettingsInput, rollout_status::RolloutStatus,
    rollout_subscription::RolloutSubscription, rollout_subscription_list::RolloutSubscriptionList,
    rollout_subscription_status::RolloutSubscriptionStatus, rollout_total::RolloutTotal,
    rollout_track::RolloutTrack, rollover::Rollover, rounding::Rounding,
    schedule_rollout::ScheduleRollout, scheduled_change::ScheduledChange,
    scheduled_change_list::ScheduledChangeList, scheduled_change_type::ScheduledChangeType,
    scheduled_event_id::ScheduledEventId, seat_activation::SeatActivation,
    section_placement::SectionPlacement, segment_context::SegmentContext,
    segment_track_event::SegmentTrackEvent, send_quote::SendQuote, sent_quote::SentQuote,
    set_rates::SetRates, shipping_address::ShippingAddress,
    sign_offline_license::SignOfflineLicense, signature_level::SignatureLevel,
    signer_role::SignerRole, signing_key::SigningKey, signing_key_status::SigningKeyStatus,
    signing_keys::SigningKeys, signing_link::SigningLink, signing_role::SigningRole,
    signup_input::SignupInput, sliding_window_reset::SlidingWindowReset,
    snapshot_resource::SnapshotResource, spend_limit::SpendLimit,
    spend_limit_action::SpendLimitAction, spend_limit_alert_event_data::SpendLimitAlertEventData,
    spend_limit_cleared_event::SpendLimitClearedEvent, spend_limit_id::SpendLimitId,
    spend_limit_list::SpendLimitList, spend_limit_reached::SpendLimitReached,
    spend_limit_reached_event::SpendLimitReachedEvent, spend_limit_set_by::SpendLimitSetBy,
    spend_limit_status::SpendLimitStatus,
    spend_limit_threshold_reached_event::SpendLimitThresholdReachedEvent, sub_line::SubLine,
    sub_line_tier::SubLineTier, subscribed_add_on::SubscribedAddOn, subscription::Subscription,
    subscription_add_on_grant::SubscriptionAddOnGrant, subscription_add_on_id::SubscriptionAddOnId,
    subscription_cancelled_event::SubscriptionCancelledEvent,
    subscription_charge::SubscriptionCharge, subscription_checkout::SubscriptionCheckout,
    subscription_created_event::SubscriptionCreatedEvent, subscription_credit::SubscriptionCredit,
    subscription_credit_grant::SubscriptionCreditGrant,
    subscription_discount_grant::SubscriptionDiscountGrant,
    subscription_ended_event::SubscriptionEndedEvent,
    subscription_entitlement::SubscriptionEntitlement,
    subscription_entitlement_grant::SubscriptionEntitlementGrant,
    subscription_entitlement_list::SubscriptionEntitlementList,
    subscription_grant::SubscriptionGrant, subscription_grant_status::SubscriptionGrantStatus,
    subscription_id::SubscriptionId, subscription_list::SubscriptionList,
    subscription_minimum_input::SubscriptionMinimumInput,
    subscription_offer_input::SubscriptionOfferInput, subscription_phase_id::SubscriptionPhaseId,
    subscription_portal::SubscriptionPortal, subscription_portal_input::SubscriptionPortalInput,
    subscription_price_change_applied_event::SubscriptionPriceChangeAppliedEvent,
    subscription_price_change_scheduled_event::SubscriptionPriceChangeScheduledEvent,
    subscription_price_change_withdrawn_event::SubscriptionPriceChangeWithdrawnEvent,
    subscription_price_component_id::SubscriptionPriceComponentId,
    subscription_ref::SubscriptionRef,
    subscription_renewal_upcoming_event::SubscriptionRenewalUpcomingEvent,
    subscription_status::SubscriptionStatus, subscription_summary::SubscriptionSummary,
    subscription_trial::SubscriptionTrial,
    subscription_trial_ended_event::SubscriptionTrialEndedEvent,
    subscription_trial_ending_soon_event::SubscriptionTrialEndingSoonEvent,
    subscription_trial_input::SubscriptionTrialInput,
    subscription_updated_event::SubscriptionUpdatedEvent,
    switch_without_payment_method::SwitchWithoutPaymentMethod,
    switch_without_payment_method_input::SwitchWithoutPaymentMethodInput,
    tax_exemption::TaxExemption, tax_status::TaxStatus, tenant::Tenant,
    tenant_environment::TenantEnvironment, tenant_id::TenantId, term::Term,
    term_cancellation::TermCancellation, term_input::TermInput, termination_fee::TerminationFee,
    text_value::TextValue, tier::Tier, tier_mode::TierMode, timeline::Timeline,
    timeline_change_effect::TimelineChangeEffect, timeline_edit::TimelineEdit,
    timeline_effect::TimelineEffect, timeline_entry::TimelineEntry,
    timeline_invoice::TimelineInvoice, timeline_item_id::TimelineItemId, timeline_op::TimelineOp,
    timeline_op_add_add_on_variant::TimelineOpAddAddOnVariant,
    timeline_op_add_discount_variant::TimelineOpAddDiscountVariant,
    timeline_op_remove_variant::TimelineOpRemoveVariant,
    timeline_op_set_phases_variant::TimelineOpSetPhasesVariant,
    timeline_op_set_term_variant::TimelineOpSetTermVariant, timeline_owner_type::TimelineOwnerType,
    timeline_preview::TimelinePreview, timing::Timing, top_up::TopUp,
    top_up_collection::TopUpCollection, top_up_status::TopUpStatus, trial_at_end::TrialAtEnd,
    trial_at_end_input::TrialAtEndInput, trial_awaits_decision::TrialAwaitsDecision,
    trial_cancels::TrialCancels, trial_converts::TrialConverts, trial_end_preview::TrialEndPreview,
    trial_ended_event_data::TrialEndedEventData, trial_ending_event_data::TrialEndingEventData,
    trial_list_param::TrialListParam, trial_missing_payment_method::TrialMissingPaymentMethod,
    trial_missing_payment_method_input::TrialMissingPaymentMethodInput,
    trial_payment_method::TrialPaymentMethod, trial_status::TrialStatus,
    trial_switches::TrialSwitches, trial_switches_input::TrialSwitchesInput,
    unattributed_metric_usage::UnattributedMetricUsage, unattributed_usage::UnattributedUsage,
    unit::Unit, unit_conversion::UnitConversion, unit_price::UnitPrice,
    unlimited_value::UnlimitedValue, unmatched::Unmatched,
    until_billing_starts_duration::UntilBillingStartsDuration, upcoming_credit::UpcomingCredit,
    upcoming_invoice::UpcomingInvoice, upcoming_invoice_change::UpcomingInvoiceChange,
    update_add_on::UpdateAddOn, update_coupon::UpdateCoupon, update_credit_note::UpdateCreditNote,
    update_credit_unit::UpdateCreditUnit,
    update_custom_property_definition::UpdateCustomPropertyDefinition,
    update_customer::UpdateCustomer, update_entitlement_override::UpdateEntitlementOverride,
    update_feature::UpdateFeature, update_feature_type::UpdateFeatureType,
    update_invoice::UpdateInvoice, update_managed_quantity::UpdateManagedQuantity,
    update_metric::UpdateMetric, update_offer::UpdateOffer, update_plan::UpdatePlan,
    update_plan_entitlement::UpdatePlanEntitlement, update_product::UpdateProduct,
    update_product_family::UpdateProductFamily, update_rate_card::UpdateRateCard,
    update_resource_type::UpdateResourceType, update_retention_offer::UpdateRetentionOffer,
    update_retention_reason::UpdateRetentionReason,
    update_retention_settings::UpdateRetentionSettings, update_spend_limit::UpdateSpendLimit,
    update_subscription::UpdateSubscription, update_tenant::UpdateTenant,
    update_wallet::UpdateWallet, update_webhook_endpoint::UpdateWebhookEndpoint,
    usage_amount::UsageAmount, usage_at_zero::UsageAtZero, usage_costs::UsageCosts,
    usage_estimate::UsageEstimate, usage_event::UsageEvent, usage_event_list::UsageEventList,
    usage_group::UsageGroup, usage_report::UsageReport, usage_source::UsageSource,
    usage_window::UsageWindow, value_feature::ValueFeature, vat_number_status::VatNumberStatus,
    version_add_on::VersionAddOn, version_status::VersionStatus, void_event::VoidEvent,
    volume_agreement_id::VolumeAgreementId, volume_agreement_ref::VolumeAgreementRef,
    volume_model::VolumeModel, wallet::Wallet,
    wallet_auto_top_up_cap_reached_event::WalletAutoTopUpCapReachedEvent,
    wallet_auto_top_up_consent_changed_event::WalletAutoTopUpConsentChangedEvent,
    wallet_auto_top_up_failed_event::WalletAutoTopUpFailedEvent,
    wallet_auto_top_up_suspended_event::WalletAutoTopUpSuspendedEvent,
    wallet_balance_low_event::WalletBalanceLowEvent,
    wallet_balance_low_event_data::WalletBalanceLowEventData, wallet_check::WalletCheck,
    wallet_credit_recovered_event::WalletCreditRecoveredEvent,
    wallet_credit_recovered_event_data::WalletCreditRecoveredEventData,
    wallet_credit_unrecovered_event::WalletCreditUnrecoveredEvent,
    wallet_credit_unrecovered_event_data::WalletCreditUnrecoveredEventData,
    wallet_debited_event::WalletDebitedEvent, wallet_debited_event_data::WalletDebitedEventData,
    wallet_depleted_event::WalletDepletedEvent,
    wallet_depleted_event_data::WalletDepletedEventData, wallet_funded_event::WalletFundedEvent,
    wallet_funded_event_data::WalletFundedEventData, wallet_list::WalletList,
    wallet_recovered_event::WalletRecoveredEvent,
    wallet_recovered_event_data::WalletRecoveredEventData, webhook_delivery::WebhookDelivery,
    webhook_delivery_id::WebhookDeliveryId, webhook_delivery_list::WebhookDeliveryList,
    webhook_endpoint::WebhookEndpoint, webhook_endpoint_id::WebhookEndpointId,
    webhook_endpoint_list::WebhookEndpointList, webhook_event::WebhookEvent,
    webhook_event_list::WebhookEventList, webhook_header::WebhookHeader,
    webhook_header_input::WebhookHeaderInput, webhook_secret::WebhookSecret, when::When,
    when_type::WhenType,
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
