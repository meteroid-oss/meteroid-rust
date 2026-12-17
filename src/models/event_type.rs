// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// An event type, as a payload's `type` names it: the resource and what happened to it
/// (`invoice.paid`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum EventType {
    MetricCreated,
    CustomerCreated,
    CustomerUpdated,
    SubscriptionCreated,
    SubscriptionUpdated,
    SubscriptionCancelled,
    SubscriptionEnded,
    InvoiceCreated,
    InvoiceFinalized,
    InvoicePaid,
    InvoiceVoided,
    InvoiceClosed,
    InvoiceMarkedUncollectible,
    InvoiceConsolidated,
    InvoiceDeleted,
    InvoiceAccountingPdfGenerated,
    QuoteAccepted,
    QuoteConverted,
    QuoteSent,
    QuoteDeclined,
    QuoteCancelled,
    QuoteExpired,
    QuoteConversionFailed,
    CreditNoteCreated,
    CreditNoteFinalized,
    CreditNoteVoided,
    PlanCreated,
    PlanPublished,
    PlanArchived,
    ProductCreated,
    ProductUpdated,
    ProductArchived,
    MetricUpdated,
    MetricArchived,
    CouponCreated,
    CouponUpdated,
    CouponArchived,
    AddonCreated,
    AddonUpdated,
    AddonArchived,
    RefundIssued,
    RefundSettled,
    RefundFailed,
    PaymentReversed,
    PaymentReinstated,
    PaymentFailed,
    PaymentSucceeded,
    WalletFunded,
    WalletDebited,
    WalletBalanceLow,
    WalletCreditUnrecovered,
    WalletCreditRecovered,
    WalletAutoTopUpFailed,
    WalletAutoTopUpSuspended,
    WalletAutoTopUpConsentChanged,
    WalletDepleted,
    WalletRecovered,
    WalletAutoTopUpCapReached,
    CreditGrantExpired,
    CreditGrantUpdated,
    EntitlementUsageThresholdReached,
    EntitlementLimitReached,
    SpendLimitThresholdReached,
    SpendLimitReached,
    SpendLimitCleared,
    CheckoutSessionPaymentKeptAsCredit,
    RetentionSessionCompleted,
    RetentionContactRequested,
    FeatureRequestCreated,
    FeatureRequestResolved,
    AlertTriggered,
    SubscriptionRenewalUpcoming,
    InvoiceFinalizeFailed,
    EntitlementOverrideEndingSoon,
    EntitlementOverrideEnded,
    SubscriptionTrialEndingSoon,
    CustomerSignalRaised,
    CustomerSignalEscalated,
    CustomerSignalResolved,
    SubscriptionTrialEnded,
    OfferApplied,
    OfferGrantEnded,
    SubscriptionPriceChangeScheduled,
    SubscriptionPriceChangeApplied,
    SubscriptionPriceChangeWithdrawn,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl EventType {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::MetricCreated => "metric.created",
            Self::CustomerCreated => "customer.created",
            Self::CustomerUpdated => "customer.updated",
            Self::SubscriptionCreated => "subscription.created",
            Self::SubscriptionUpdated => "subscription.updated",
            Self::SubscriptionCancelled => "subscription.cancelled",
            Self::SubscriptionEnded => "subscription.ended",
            Self::InvoiceCreated => "invoice.created",
            Self::InvoiceFinalized => "invoice.finalized",
            Self::InvoicePaid => "invoice.paid",
            Self::InvoiceVoided => "invoice.voided",
            Self::InvoiceClosed => "invoice.closed",
            Self::InvoiceMarkedUncollectible => "invoice.marked_uncollectible",
            Self::InvoiceConsolidated => "invoice.consolidated",
            Self::InvoiceDeleted => "invoice.deleted",
            Self::InvoiceAccountingPdfGenerated => "invoice.accounting_pdf_generated",
            Self::QuoteAccepted => "quote.accepted",
            Self::QuoteConverted => "quote.converted",
            Self::QuoteSent => "quote.sent",
            Self::QuoteDeclined => "quote.declined",
            Self::QuoteCancelled => "quote.cancelled",
            Self::QuoteExpired => "quote.expired",
            Self::QuoteConversionFailed => "quote.conversion_failed",
            Self::CreditNoteCreated => "credit_note.created",
            Self::CreditNoteFinalized => "credit_note.finalized",
            Self::CreditNoteVoided => "credit_note.voided",
            Self::PlanCreated => "plan.created",
            Self::PlanPublished => "plan.published",
            Self::PlanArchived => "plan.archived",
            Self::ProductCreated => "product.created",
            Self::ProductUpdated => "product.updated",
            Self::ProductArchived => "product.archived",
            Self::MetricUpdated => "metric.updated",
            Self::MetricArchived => "metric.archived",
            Self::CouponCreated => "coupon.created",
            Self::CouponUpdated => "coupon.updated",
            Self::CouponArchived => "coupon.archived",
            Self::AddonCreated => "addon.created",
            Self::AddonUpdated => "addon.updated",
            Self::AddonArchived => "addon.archived",
            Self::RefundIssued => "refund.issued",
            Self::RefundSettled => "refund.settled",
            Self::RefundFailed => "refund.failed",
            Self::PaymentReversed => "payment.reversed",
            Self::PaymentReinstated => "payment.reinstated",
            Self::PaymentFailed => "payment.failed",
            Self::PaymentSucceeded => "payment.succeeded",
            Self::WalletFunded => "wallet.funded",
            Self::WalletDebited => "wallet.debited",
            Self::WalletBalanceLow => "wallet.balance_low",
            Self::WalletCreditUnrecovered => "wallet.credit_unrecovered",
            Self::WalletCreditRecovered => "wallet.credit_recovered",
            Self::WalletAutoTopUpFailed => "wallet.auto_top_up_failed",
            Self::WalletAutoTopUpSuspended => "wallet.auto_top_up_suspended",
            Self::WalletAutoTopUpConsentChanged => "wallet.auto_top_up_consent_changed",
            Self::WalletDepleted => "wallet.depleted",
            Self::WalletRecovered => "wallet.recovered",
            Self::WalletAutoTopUpCapReached => "wallet.auto_top_up_cap_reached",
            Self::CreditGrantExpired => "credit_grant.expired",
            Self::CreditGrantUpdated => "credit_grant.updated",
            Self::EntitlementUsageThresholdReached => "entitlement.usage_threshold_reached",
            Self::EntitlementLimitReached => "entitlement.limit_reached",
            Self::SpendLimitThresholdReached => "spend_limit.threshold_reached",
            Self::SpendLimitReached => "spend_limit.reached",
            Self::SpendLimitCleared => "spend_limit.cleared",
            Self::CheckoutSessionPaymentKeptAsCredit => "checkout_session.payment_kept_as_credit",
            Self::RetentionSessionCompleted => "retention.session_completed",
            Self::RetentionContactRequested => "retention.contact_requested",
            Self::FeatureRequestCreated => "feature_request.created",
            Self::FeatureRequestResolved => "feature_request.resolved",
            Self::AlertTriggered => "alert.triggered",
            Self::SubscriptionRenewalUpcoming => "subscription.renewal_upcoming",
            Self::InvoiceFinalizeFailed => "invoice.finalize_failed",
            Self::EntitlementOverrideEndingSoon => "entitlement.override_ending_soon",
            Self::EntitlementOverrideEnded => "entitlement.override_ended",
            Self::SubscriptionTrialEndingSoon => "subscription.trial_ending_soon",
            Self::CustomerSignalRaised => "customer_signal.raised",
            Self::CustomerSignalEscalated => "customer_signal.escalated",
            Self::CustomerSignalResolved => "customer_signal.resolved",
            Self::SubscriptionTrialEnded => "subscription.trial_ended",
            Self::OfferApplied => "offer.applied",
            Self::OfferGrantEnded => "offer.grant_ended",
            Self::SubscriptionPriceChangeScheduled => "subscription.price_change.scheduled",
            Self::SubscriptionPriceChangeApplied => "subscription.price_change.applied",
            Self::SubscriptionPriceChangeWithdrawn => "subscription.price_change.withdrawn",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for EventType {
    fn from(value: &str) -> Self {
        match value {
            "metric.created" => Self::MetricCreated,
            "customer.created" => Self::CustomerCreated,
            "customer.updated" => Self::CustomerUpdated,
            "subscription.created" => Self::SubscriptionCreated,
            "subscription.updated" => Self::SubscriptionUpdated,
            "subscription.cancelled" => Self::SubscriptionCancelled,
            "subscription.ended" => Self::SubscriptionEnded,
            "invoice.created" => Self::InvoiceCreated,
            "invoice.finalized" => Self::InvoiceFinalized,
            "invoice.paid" => Self::InvoicePaid,
            "invoice.voided" => Self::InvoiceVoided,
            "invoice.closed" => Self::InvoiceClosed,
            "invoice.marked_uncollectible" => Self::InvoiceMarkedUncollectible,
            "invoice.consolidated" => Self::InvoiceConsolidated,
            "invoice.deleted" => Self::InvoiceDeleted,
            "invoice.accounting_pdf_generated" => Self::InvoiceAccountingPdfGenerated,
            "quote.accepted" => Self::QuoteAccepted,
            "quote.converted" => Self::QuoteConverted,
            "quote.sent" => Self::QuoteSent,
            "quote.declined" => Self::QuoteDeclined,
            "quote.cancelled" => Self::QuoteCancelled,
            "quote.expired" => Self::QuoteExpired,
            "quote.conversion_failed" => Self::QuoteConversionFailed,
            "credit_note.created" => Self::CreditNoteCreated,
            "credit_note.finalized" => Self::CreditNoteFinalized,
            "credit_note.voided" => Self::CreditNoteVoided,
            "plan.created" => Self::PlanCreated,
            "plan.published" => Self::PlanPublished,
            "plan.archived" => Self::PlanArchived,
            "product.created" => Self::ProductCreated,
            "product.updated" => Self::ProductUpdated,
            "product.archived" => Self::ProductArchived,
            "metric.updated" => Self::MetricUpdated,
            "metric.archived" => Self::MetricArchived,
            "coupon.created" => Self::CouponCreated,
            "coupon.updated" => Self::CouponUpdated,
            "coupon.archived" => Self::CouponArchived,
            "addon.created" => Self::AddonCreated,
            "addon.updated" => Self::AddonUpdated,
            "addon.archived" => Self::AddonArchived,
            "refund.issued" => Self::RefundIssued,
            "refund.settled" => Self::RefundSettled,
            "refund.failed" => Self::RefundFailed,
            "payment.reversed" => Self::PaymentReversed,
            "payment.reinstated" => Self::PaymentReinstated,
            "payment.failed" => Self::PaymentFailed,
            "payment.succeeded" => Self::PaymentSucceeded,
            "wallet.funded" => Self::WalletFunded,
            "wallet.debited" => Self::WalletDebited,
            "wallet.balance_low" => Self::WalletBalanceLow,
            "wallet.credit_unrecovered" => Self::WalletCreditUnrecovered,
            "wallet.credit_recovered" => Self::WalletCreditRecovered,
            "wallet.auto_top_up_failed" => Self::WalletAutoTopUpFailed,
            "wallet.auto_top_up_suspended" => Self::WalletAutoTopUpSuspended,
            "wallet.auto_top_up_consent_changed" => Self::WalletAutoTopUpConsentChanged,
            "wallet.depleted" => Self::WalletDepleted,
            "wallet.recovered" => Self::WalletRecovered,
            "wallet.auto_top_up_cap_reached" => Self::WalletAutoTopUpCapReached,
            "credit_grant.expired" => Self::CreditGrantExpired,
            "credit_grant.updated" => Self::CreditGrantUpdated,
            "entitlement.usage_threshold_reached" => Self::EntitlementUsageThresholdReached,
            "entitlement.limit_reached" => Self::EntitlementLimitReached,
            "spend_limit.threshold_reached" => Self::SpendLimitThresholdReached,
            "spend_limit.reached" => Self::SpendLimitReached,
            "spend_limit.cleared" => Self::SpendLimitCleared,
            "checkout_session.payment_kept_as_credit" => Self::CheckoutSessionPaymentKeptAsCredit,
            "retention.session_completed" => Self::RetentionSessionCompleted,
            "retention.contact_requested" => Self::RetentionContactRequested,
            "feature_request.created" => Self::FeatureRequestCreated,
            "feature_request.resolved" => Self::FeatureRequestResolved,
            "alert.triggered" => Self::AlertTriggered,
            "subscription.renewal_upcoming" => Self::SubscriptionRenewalUpcoming,
            "invoice.finalize_failed" => Self::InvoiceFinalizeFailed,
            "entitlement.override_ending_soon" => Self::EntitlementOverrideEndingSoon,
            "entitlement.override_ended" => Self::EntitlementOverrideEnded,
            "subscription.trial_ending_soon" => Self::SubscriptionTrialEndingSoon,
            "customer_signal.raised" => Self::CustomerSignalRaised,
            "customer_signal.escalated" => Self::CustomerSignalEscalated,
            "customer_signal.resolved" => Self::CustomerSignalResolved,
            "subscription.trial_ended" => Self::SubscriptionTrialEnded,
            "offer.applied" => Self::OfferApplied,
            "offer.grant_ended" => Self::OfferGrantEnded,
            "subscription.price_change.scheduled" => Self::SubscriptionPriceChangeScheduled,
            "subscription.price_change.applied" => Self::SubscriptionPriceChangeApplied,
            "subscription.price_change.withdrawn" => Self::SubscriptionPriceChangeWithdrawn,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for EventType {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for EventType {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for EventType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for EventType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for EventType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for EventType {
    fn encode(&self) -> String {
        self.to_string()
    }
}
