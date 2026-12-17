// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    addon_archived_event::AddonArchivedEvent, addon_created_event::AddonCreatedEvent,
    addon_updated_event::AddonUpdatedEvent, alert_triggered_event::AlertTriggeredEvent,
    checkout_session_payment_kept_as_credit_event::CheckoutSessionPaymentKeptAsCreditEvent,
    coupon_archived_event::CouponArchivedEvent, coupon_created_event::CouponCreatedEvent,
    coupon_updated_event::CouponUpdatedEvent, credit_grant_expired_event::CreditGrantExpiredEvent,
    credit_grant_updated_event::CreditGrantUpdatedEvent,
    credit_note_created_event::CreditNoteCreatedEvent,
    credit_note_finalized_event::CreditNoteFinalizedEvent,
    credit_note_voided_event::CreditNoteVoidedEvent, customer_created_event::CustomerCreatedEvent,
    customer_signal_escalated_event::CustomerSignalEscalatedEvent,
    customer_signal_raised_event::CustomerSignalRaisedEvent,
    customer_signal_resolved_event::CustomerSignalResolvedEvent,
    customer_updated_event::CustomerUpdatedEvent,
    entitlement_limit_reached_event::EntitlementLimitReachedEvent,
    entitlement_override_ended_event::EntitlementOverrideEndedEvent,
    entitlement_override_ending_soon_event::EntitlementOverrideEndingSoonEvent,
    entitlement_usage_threshold_reached_event::EntitlementUsageThresholdReachedEvent,
    feature_request_created_event::FeatureRequestCreatedEvent,
    feature_request_resolved_event::FeatureRequestResolvedEvent,
    invoice_accounting_pdf_generated_event::InvoiceAccountingPdfGeneratedEvent,
    invoice_closed_event::InvoiceClosedEvent, invoice_consolidated_event::InvoiceConsolidatedEvent,
    invoice_created_event::InvoiceCreatedEvent, invoice_deleted_event::InvoiceDeletedEvent,
    invoice_finalize_failed_event::InvoiceFinalizeFailedEvent,
    invoice_finalized_event::InvoiceFinalizedEvent,
    invoice_marked_uncollectible_event::InvoiceMarkedUncollectibleEvent,
    invoice_paid_event::InvoicePaidEvent, invoice_voided_event::InvoiceVoidedEvent,
    metric_archived_event::MetricArchivedEvent, metric_created_event::MetricCreatedEvent,
    metric_updated_event::MetricUpdatedEvent, offer_applied_event::OfferAppliedEvent,
    offer_grant_ended_event::OfferGrantEndedEvent, payment_failed_event::PaymentFailedEvent,
    payment_reinstated_event::PaymentReinstatedEvent, payment_reversed_event::PaymentReversedEvent,
    payment_succeeded_event::PaymentSucceededEvent, plan_archived_event::PlanArchivedEvent,
    plan_created_event::PlanCreatedEvent, plan_published_event::PlanPublishedEvent,
    product_archived_event::ProductArchivedEvent, product_created_event::ProductCreatedEvent,
    product_updated_event::ProductUpdatedEvent, quote_accepted_event::QuoteAcceptedEvent,
    quote_cancelled_event::QuoteCancelledEvent,
    quote_conversion_failed_event::QuoteConversionFailedEvent,
    quote_converted_event::QuoteConvertedEvent, quote_declined_event::QuoteDeclinedEvent,
    quote_expired_event::QuoteExpiredEvent, quote_sent_event::QuoteSentEvent,
    refund_failed_event::RefundFailedEvent, refund_issued_event::RefundIssuedEvent,
    refund_settled_event::RefundSettledEvent,
    retention_contact_requested_event::RetentionContactRequestedEvent,
    retention_session_completed_event::RetentionSessionCompletedEvent,
    spend_limit_cleared_event::SpendLimitClearedEvent,
    spend_limit_reached_event::SpendLimitReachedEvent,
    spend_limit_threshold_reached_event::SpendLimitThresholdReachedEvent,
    subscription_cancelled_event::SubscriptionCancelledEvent,
    subscription_created_event::SubscriptionCreatedEvent,
    subscription_ended_event::SubscriptionEndedEvent,
    subscription_price_change_applied_event::SubscriptionPriceChangeAppliedEvent,
    subscription_price_change_scheduled_event::SubscriptionPriceChangeScheduledEvent,
    subscription_price_change_withdrawn_event::SubscriptionPriceChangeWithdrawnEvent,
    subscription_renewal_upcoming_event::SubscriptionRenewalUpcomingEvent,
    subscription_trial_ended_event::SubscriptionTrialEndedEvent,
    subscription_trial_ending_soon_event::SubscriptionTrialEndingSoonEvent,
    subscription_updated_event::SubscriptionUpdatedEvent,
    wallet_auto_top_up_cap_reached_event::WalletAutoTopUpCapReachedEvent,
    wallet_auto_top_up_consent_changed_event::WalletAutoTopUpConsentChangedEvent,
    wallet_auto_top_up_failed_event::WalletAutoTopUpFailedEvent,
    wallet_auto_top_up_suspended_event::WalletAutoTopUpSuspendedEvent,
    wallet_balance_low_event::WalletBalanceLowEvent,
    wallet_credit_recovered_event::WalletCreditRecoveredEvent,
    wallet_credit_unrecovered_event::WalletCreditUnrecoveredEvent,
    wallet_debited_event::WalletDebitedEvent, wallet_depleted_event::WalletDepletedEvent,
    wallet_funded_event::WalletFundedEvent, wallet_recovered_event::WalletRecoveredEvent,
};
use crate::models::codec;

/// Any event's payload, told apart by its `type`: what an endpoint receives, whichever event types it subscribes to.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum WebhookEvent {
    AddonArchived(AddonArchivedEvent),
    AddonCreated(AddonCreatedEvent),
    AddonUpdated(AddonUpdatedEvent),
    AlertTriggered(AlertTriggeredEvent),
    CheckoutSessionPaymentKeptAsCredit(CheckoutSessionPaymentKeptAsCreditEvent),
    CouponArchived(CouponArchivedEvent),
    CouponCreated(CouponCreatedEvent),
    CouponUpdated(CouponUpdatedEvent),
    CreditGrantExpired(CreditGrantExpiredEvent),
    CreditGrantUpdated(CreditGrantUpdatedEvent),
    CreditNoteCreated(CreditNoteCreatedEvent),
    CreditNoteFinalized(CreditNoteFinalizedEvent),
    CreditNoteVoided(CreditNoteVoidedEvent),
    CustomerCreated(CustomerCreatedEvent),
    CustomerUpdated(CustomerUpdatedEvent),
    CustomerSignalEscalated(CustomerSignalEscalatedEvent),
    CustomerSignalRaised(CustomerSignalRaisedEvent),
    CustomerSignalResolved(CustomerSignalResolvedEvent),
    EntitlementLimitReached(EntitlementLimitReachedEvent),
    EntitlementOverrideEnded(EntitlementOverrideEndedEvent),
    EntitlementOverrideEndingSoon(EntitlementOverrideEndingSoonEvent),
    EntitlementUsageThresholdReached(EntitlementUsageThresholdReachedEvent),
    FeatureRequestCreated(FeatureRequestCreatedEvent),
    FeatureRequestResolved(FeatureRequestResolvedEvent),
    InvoiceAccountingPdfGenerated(InvoiceAccountingPdfGeneratedEvent),
    InvoiceClosed(InvoiceClosedEvent),
    InvoiceConsolidated(InvoiceConsolidatedEvent),
    InvoiceCreated(InvoiceCreatedEvent),
    InvoiceDeleted(InvoiceDeletedEvent),
    InvoiceFinalizeFailed(InvoiceFinalizeFailedEvent),
    InvoiceFinalized(InvoiceFinalizedEvent),
    InvoiceMarkedUncollectible(InvoiceMarkedUncollectibleEvent),
    InvoicePaid(InvoicePaidEvent),
    InvoiceVoided(InvoiceVoidedEvent),
    MetricArchived(MetricArchivedEvent),
    MetricCreated(MetricCreatedEvent),
    MetricUpdated(MetricUpdatedEvent),
    OfferApplied(OfferAppliedEvent),
    OfferGrantEnded(Box<OfferGrantEndedEvent>),
    PaymentFailed(PaymentFailedEvent),
    PaymentReinstated(PaymentReinstatedEvent),
    PaymentReversed(PaymentReversedEvent),
    PaymentSucceeded(PaymentSucceededEvent),
    PlanArchived(PlanArchivedEvent),
    PlanCreated(PlanCreatedEvent),
    PlanPublished(PlanPublishedEvent),
    ProductArchived(ProductArchivedEvent),
    ProductCreated(ProductCreatedEvent),
    ProductUpdated(ProductUpdatedEvent),
    QuoteAccepted(QuoteAcceptedEvent),
    QuoteCancelled(QuoteCancelledEvent),
    QuoteConversionFailed(QuoteConversionFailedEvent),
    QuoteConverted(QuoteConvertedEvent),
    QuoteDeclined(QuoteDeclinedEvent),
    QuoteExpired(QuoteExpiredEvent),
    QuoteSent(QuoteSentEvent),
    RefundFailed(RefundFailedEvent),
    RefundIssued(RefundIssuedEvent),
    RefundSettled(RefundSettledEvent),
    RetentionContactRequested(RetentionContactRequestedEvent),
    RetentionSessionCompleted(RetentionSessionCompletedEvent),
    SpendLimitCleared(SpendLimitClearedEvent),
    SpendLimitReached(SpendLimitReachedEvent),
    SpendLimitThresholdReached(SpendLimitThresholdReachedEvent),
    SubscriptionCancelled(SubscriptionCancelledEvent),
    SubscriptionCreated(SubscriptionCreatedEvent),
    SubscriptionEnded(SubscriptionEndedEvent),
    SubscriptionPriceChangeApplied(SubscriptionPriceChangeAppliedEvent),
    SubscriptionPriceChangeScheduled(SubscriptionPriceChangeScheduledEvent),
    SubscriptionPriceChangeWithdrawn(SubscriptionPriceChangeWithdrawnEvent),
    SubscriptionRenewalUpcoming(SubscriptionRenewalUpcomingEvent),
    SubscriptionTrialEnded(SubscriptionTrialEndedEvent),
    SubscriptionTrialEndingSoon(SubscriptionTrialEndingSoonEvent),
    SubscriptionUpdated(SubscriptionUpdatedEvent),
    WalletAutoTopUpCapReached(WalletAutoTopUpCapReachedEvent),
    WalletAutoTopUpConsentChanged(WalletAutoTopUpConsentChangedEvent),
    WalletAutoTopUpFailed(WalletAutoTopUpFailedEvent),
    WalletAutoTopUpSuspended(WalletAutoTopUpSuspendedEvent),
    WalletBalanceLow(WalletBalanceLowEvent),
    WalletCreditRecovered(WalletCreditRecoveredEvent),
    WalletCreditUnrecovered(WalletCreditUnrecoveredEvent),
    WalletDebited(WalletDebitedEvent),
    WalletDepleted(WalletDepletedEvent),
    WalletFunded(WalletFundedEvent),
    WalletRecovered(WalletRecoveredEvent),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl WebhookEvent {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::AddonArchived(_) => Some("addon.archived"),
            Self::AddonCreated(_) => Some("addon.created"),
            Self::AddonUpdated(_) => Some("addon.updated"),
            Self::AlertTriggered(_) => Some("alert.triggered"),
            Self::CheckoutSessionPaymentKeptAsCredit(_) => {
                Some("checkout_session.payment_kept_as_credit")
            }
            Self::CouponArchived(_) => Some("coupon.archived"),
            Self::CouponCreated(_) => Some("coupon.created"),
            Self::CouponUpdated(_) => Some("coupon.updated"),
            Self::CreditGrantExpired(_) => Some("credit_grant.expired"),
            Self::CreditGrantUpdated(_) => Some("credit_grant.updated"),
            Self::CreditNoteCreated(_) => Some("credit_note.created"),
            Self::CreditNoteFinalized(_) => Some("credit_note.finalized"),
            Self::CreditNoteVoided(_) => Some("credit_note.voided"),
            Self::CustomerCreated(_) => Some("customer.created"),
            Self::CustomerUpdated(_) => Some("customer.updated"),
            Self::CustomerSignalEscalated(_) => Some("customer_signal.escalated"),
            Self::CustomerSignalRaised(_) => Some("customer_signal.raised"),
            Self::CustomerSignalResolved(_) => Some("customer_signal.resolved"),
            Self::EntitlementLimitReached(_) => Some("entitlement.limit_reached"),
            Self::EntitlementOverrideEnded(_) => Some("entitlement.override_ended"),
            Self::EntitlementOverrideEndingSoon(_) => Some("entitlement.override_ending_soon"),
            Self::EntitlementUsageThresholdReached(_) => {
                Some("entitlement.usage_threshold_reached")
            }
            Self::FeatureRequestCreated(_) => Some("feature_request.created"),
            Self::FeatureRequestResolved(_) => Some("feature_request.resolved"),
            Self::InvoiceAccountingPdfGenerated(_) => Some("invoice.accounting_pdf_generated"),
            Self::InvoiceClosed(_) => Some("invoice.closed"),
            Self::InvoiceConsolidated(_) => Some("invoice.consolidated"),
            Self::InvoiceCreated(_) => Some("invoice.created"),
            Self::InvoiceDeleted(_) => Some("invoice.deleted"),
            Self::InvoiceFinalizeFailed(_) => Some("invoice.finalize_failed"),
            Self::InvoiceFinalized(_) => Some("invoice.finalized"),
            Self::InvoiceMarkedUncollectible(_) => Some("invoice.marked_uncollectible"),
            Self::InvoicePaid(_) => Some("invoice.paid"),
            Self::InvoiceVoided(_) => Some("invoice.voided"),
            Self::MetricArchived(_) => Some("metric.archived"),
            Self::MetricCreated(_) => Some("metric.created"),
            Self::MetricUpdated(_) => Some("metric.updated"),
            Self::OfferApplied(_) => Some("offer.applied"),
            Self::OfferGrantEnded(_) => Some("offer.grant_ended"),
            Self::PaymentFailed(_) => Some("payment.failed"),
            Self::PaymentReinstated(_) => Some("payment.reinstated"),
            Self::PaymentReversed(_) => Some("payment.reversed"),
            Self::PaymentSucceeded(_) => Some("payment.succeeded"),
            Self::PlanArchived(_) => Some("plan.archived"),
            Self::PlanCreated(_) => Some("plan.created"),
            Self::PlanPublished(_) => Some("plan.published"),
            Self::ProductArchived(_) => Some("product.archived"),
            Self::ProductCreated(_) => Some("product.created"),
            Self::ProductUpdated(_) => Some("product.updated"),
            Self::QuoteAccepted(_) => Some("quote.accepted"),
            Self::QuoteCancelled(_) => Some("quote.cancelled"),
            Self::QuoteConversionFailed(_) => Some("quote.conversion_failed"),
            Self::QuoteConverted(_) => Some("quote.converted"),
            Self::QuoteDeclined(_) => Some("quote.declined"),
            Self::QuoteExpired(_) => Some("quote.expired"),
            Self::QuoteSent(_) => Some("quote.sent"),
            Self::RefundFailed(_) => Some("refund.failed"),
            Self::RefundIssued(_) => Some("refund.issued"),
            Self::RefundSettled(_) => Some("refund.settled"),
            Self::RetentionContactRequested(_) => Some("retention.contact_requested"),
            Self::RetentionSessionCompleted(_) => Some("retention.session_completed"),
            Self::SpendLimitCleared(_) => Some("spend_limit.cleared"),
            Self::SpendLimitReached(_) => Some("spend_limit.reached"),
            Self::SpendLimitThresholdReached(_) => Some("spend_limit.threshold_reached"),
            Self::SubscriptionCancelled(_) => Some("subscription.cancelled"),
            Self::SubscriptionCreated(_) => Some("subscription.created"),
            Self::SubscriptionEnded(_) => Some("subscription.ended"),
            Self::SubscriptionPriceChangeApplied(_) => Some("subscription.price_change.applied"),
            Self::SubscriptionPriceChangeScheduled(_) => {
                Some("subscription.price_change.scheduled")
            }
            Self::SubscriptionPriceChangeWithdrawn(_) => {
                Some("subscription.price_change.withdrawn")
            }
            Self::SubscriptionRenewalUpcoming(_) => Some("subscription.renewal_upcoming"),
            Self::SubscriptionTrialEnded(_) => Some("subscription.trial_ended"),
            Self::SubscriptionTrialEndingSoon(_) => Some("subscription.trial_ending_soon"),
            Self::SubscriptionUpdated(_) => Some("subscription.updated"),
            Self::WalletAutoTopUpCapReached(_) => Some("wallet.auto_top_up_cap_reached"),
            Self::WalletAutoTopUpConsentChanged(_) => Some("wallet.auto_top_up_consent_changed"),
            Self::WalletAutoTopUpFailed(_) => Some("wallet.auto_top_up_failed"),
            Self::WalletAutoTopUpSuspended(_) => Some("wallet.auto_top_up_suspended"),
            Self::WalletBalanceLow(_) => Some("wallet.balance_low"),
            Self::WalletCreditRecovered(_) => Some("wallet.credit_recovered"),
            Self::WalletCreditUnrecovered(_) => Some("wallet.credit_unrecovered"),
            Self::WalletDebited(_) => Some("wallet.debited"),
            Self::WalletDepleted(_) => Some("wallet.depleted"),
            Self::WalletFunded(_) => Some("wallet.funded"),
            Self::WalletRecovered(_) => Some("wallet.recovered"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<AddonArchivedEvent> for WebhookEvent {
    fn from(value: AddonArchivedEvent) -> Self {
        Self::AddonArchived(value)
    }
}

impl From<AddonCreatedEvent> for WebhookEvent {
    fn from(value: AddonCreatedEvent) -> Self {
        Self::AddonCreated(value)
    }
}

impl From<AddonUpdatedEvent> for WebhookEvent {
    fn from(value: AddonUpdatedEvent) -> Self {
        Self::AddonUpdated(value)
    }
}

impl From<AlertTriggeredEvent> for WebhookEvent {
    fn from(value: AlertTriggeredEvent) -> Self {
        Self::AlertTriggered(value)
    }
}

impl From<CheckoutSessionPaymentKeptAsCreditEvent> for WebhookEvent {
    fn from(value: CheckoutSessionPaymentKeptAsCreditEvent) -> Self {
        Self::CheckoutSessionPaymentKeptAsCredit(value)
    }
}

impl From<CouponArchivedEvent> for WebhookEvent {
    fn from(value: CouponArchivedEvent) -> Self {
        Self::CouponArchived(value)
    }
}

impl From<CouponCreatedEvent> for WebhookEvent {
    fn from(value: CouponCreatedEvent) -> Self {
        Self::CouponCreated(value)
    }
}

impl From<CouponUpdatedEvent> for WebhookEvent {
    fn from(value: CouponUpdatedEvent) -> Self {
        Self::CouponUpdated(value)
    }
}

impl From<CreditGrantExpiredEvent> for WebhookEvent {
    fn from(value: CreditGrantExpiredEvent) -> Self {
        Self::CreditGrantExpired(value)
    }
}

impl From<CreditGrantUpdatedEvent> for WebhookEvent {
    fn from(value: CreditGrantUpdatedEvent) -> Self {
        Self::CreditGrantUpdated(value)
    }
}

impl From<CreditNoteCreatedEvent> for WebhookEvent {
    fn from(value: CreditNoteCreatedEvent) -> Self {
        Self::CreditNoteCreated(value)
    }
}

impl From<CreditNoteFinalizedEvent> for WebhookEvent {
    fn from(value: CreditNoteFinalizedEvent) -> Self {
        Self::CreditNoteFinalized(value)
    }
}

impl From<CreditNoteVoidedEvent> for WebhookEvent {
    fn from(value: CreditNoteVoidedEvent) -> Self {
        Self::CreditNoteVoided(value)
    }
}

impl From<CustomerCreatedEvent> for WebhookEvent {
    fn from(value: CustomerCreatedEvent) -> Self {
        Self::CustomerCreated(value)
    }
}

impl From<CustomerUpdatedEvent> for WebhookEvent {
    fn from(value: CustomerUpdatedEvent) -> Self {
        Self::CustomerUpdated(value)
    }
}

impl From<CustomerSignalEscalatedEvent> for WebhookEvent {
    fn from(value: CustomerSignalEscalatedEvent) -> Self {
        Self::CustomerSignalEscalated(value)
    }
}

impl From<CustomerSignalRaisedEvent> for WebhookEvent {
    fn from(value: CustomerSignalRaisedEvent) -> Self {
        Self::CustomerSignalRaised(value)
    }
}

impl From<CustomerSignalResolvedEvent> for WebhookEvent {
    fn from(value: CustomerSignalResolvedEvent) -> Self {
        Self::CustomerSignalResolved(value)
    }
}

impl From<EntitlementLimitReachedEvent> for WebhookEvent {
    fn from(value: EntitlementLimitReachedEvent) -> Self {
        Self::EntitlementLimitReached(value)
    }
}

impl From<EntitlementOverrideEndedEvent> for WebhookEvent {
    fn from(value: EntitlementOverrideEndedEvent) -> Self {
        Self::EntitlementOverrideEnded(value)
    }
}

impl From<EntitlementOverrideEndingSoonEvent> for WebhookEvent {
    fn from(value: EntitlementOverrideEndingSoonEvent) -> Self {
        Self::EntitlementOverrideEndingSoon(value)
    }
}

impl From<EntitlementUsageThresholdReachedEvent> for WebhookEvent {
    fn from(value: EntitlementUsageThresholdReachedEvent) -> Self {
        Self::EntitlementUsageThresholdReached(value)
    }
}

impl From<FeatureRequestCreatedEvent> for WebhookEvent {
    fn from(value: FeatureRequestCreatedEvent) -> Self {
        Self::FeatureRequestCreated(value)
    }
}

impl From<FeatureRequestResolvedEvent> for WebhookEvent {
    fn from(value: FeatureRequestResolvedEvent) -> Self {
        Self::FeatureRequestResolved(value)
    }
}

impl From<InvoiceAccountingPdfGeneratedEvent> for WebhookEvent {
    fn from(value: InvoiceAccountingPdfGeneratedEvent) -> Self {
        Self::InvoiceAccountingPdfGenerated(value)
    }
}

impl From<InvoiceClosedEvent> for WebhookEvent {
    fn from(value: InvoiceClosedEvent) -> Self {
        Self::InvoiceClosed(value)
    }
}

impl From<InvoiceConsolidatedEvent> for WebhookEvent {
    fn from(value: InvoiceConsolidatedEvent) -> Self {
        Self::InvoiceConsolidated(value)
    }
}

impl From<InvoiceCreatedEvent> for WebhookEvent {
    fn from(value: InvoiceCreatedEvent) -> Self {
        Self::InvoiceCreated(value)
    }
}

impl From<InvoiceDeletedEvent> for WebhookEvent {
    fn from(value: InvoiceDeletedEvent) -> Self {
        Self::InvoiceDeleted(value)
    }
}

impl From<InvoiceFinalizeFailedEvent> for WebhookEvent {
    fn from(value: InvoiceFinalizeFailedEvent) -> Self {
        Self::InvoiceFinalizeFailed(value)
    }
}

impl From<InvoiceFinalizedEvent> for WebhookEvent {
    fn from(value: InvoiceFinalizedEvent) -> Self {
        Self::InvoiceFinalized(value)
    }
}

impl From<InvoiceMarkedUncollectibleEvent> for WebhookEvent {
    fn from(value: InvoiceMarkedUncollectibleEvent) -> Self {
        Self::InvoiceMarkedUncollectible(value)
    }
}

impl From<InvoicePaidEvent> for WebhookEvent {
    fn from(value: InvoicePaidEvent) -> Self {
        Self::InvoicePaid(value)
    }
}

impl From<InvoiceVoidedEvent> for WebhookEvent {
    fn from(value: InvoiceVoidedEvent) -> Self {
        Self::InvoiceVoided(value)
    }
}

impl From<MetricArchivedEvent> for WebhookEvent {
    fn from(value: MetricArchivedEvent) -> Self {
        Self::MetricArchived(value)
    }
}

impl From<MetricCreatedEvent> for WebhookEvent {
    fn from(value: MetricCreatedEvent) -> Self {
        Self::MetricCreated(value)
    }
}

impl From<MetricUpdatedEvent> for WebhookEvent {
    fn from(value: MetricUpdatedEvent) -> Self {
        Self::MetricUpdated(value)
    }
}

impl From<OfferAppliedEvent> for WebhookEvent {
    fn from(value: OfferAppliedEvent) -> Self {
        Self::OfferApplied(value)
    }
}

impl From<OfferGrantEndedEvent> for WebhookEvent {
    fn from(value: OfferGrantEndedEvent) -> Self {
        Self::OfferGrantEnded(Box::new(value))
    }
}

impl From<PaymentFailedEvent> for WebhookEvent {
    fn from(value: PaymentFailedEvent) -> Self {
        Self::PaymentFailed(value)
    }
}

impl From<PaymentReinstatedEvent> for WebhookEvent {
    fn from(value: PaymentReinstatedEvent) -> Self {
        Self::PaymentReinstated(value)
    }
}

impl From<PaymentReversedEvent> for WebhookEvent {
    fn from(value: PaymentReversedEvent) -> Self {
        Self::PaymentReversed(value)
    }
}

impl From<PaymentSucceededEvent> for WebhookEvent {
    fn from(value: PaymentSucceededEvent) -> Self {
        Self::PaymentSucceeded(value)
    }
}

impl From<PlanArchivedEvent> for WebhookEvent {
    fn from(value: PlanArchivedEvent) -> Self {
        Self::PlanArchived(value)
    }
}

impl From<PlanCreatedEvent> for WebhookEvent {
    fn from(value: PlanCreatedEvent) -> Self {
        Self::PlanCreated(value)
    }
}

impl From<PlanPublishedEvent> for WebhookEvent {
    fn from(value: PlanPublishedEvent) -> Self {
        Self::PlanPublished(value)
    }
}

impl From<ProductArchivedEvent> for WebhookEvent {
    fn from(value: ProductArchivedEvent) -> Self {
        Self::ProductArchived(value)
    }
}

impl From<ProductCreatedEvent> for WebhookEvent {
    fn from(value: ProductCreatedEvent) -> Self {
        Self::ProductCreated(value)
    }
}

impl From<ProductUpdatedEvent> for WebhookEvent {
    fn from(value: ProductUpdatedEvent) -> Self {
        Self::ProductUpdated(value)
    }
}

impl From<QuoteAcceptedEvent> for WebhookEvent {
    fn from(value: QuoteAcceptedEvent) -> Self {
        Self::QuoteAccepted(value)
    }
}

impl From<QuoteCancelledEvent> for WebhookEvent {
    fn from(value: QuoteCancelledEvent) -> Self {
        Self::QuoteCancelled(value)
    }
}

impl From<QuoteConversionFailedEvent> for WebhookEvent {
    fn from(value: QuoteConversionFailedEvent) -> Self {
        Self::QuoteConversionFailed(value)
    }
}

impl From<QuoteConvertedEvent> for WebhookEvent {
    fn from(value: QuoteConvertedEvent) -> Self {
        Self::QuoteConverted(value)
    }
}

impl From<QuoteDeclinedEvent> for WebhookEvent {
    fn from(value: QuoteDeclinedEvent) -> Self {
        Self::QuoteDeclined(value)
    }
}

impl From<QuoteExpiredEvent> for WebhookEvent {
    fn from(value: QuoteExpiredEvent) -> Self {
        Self::QuoteExpired(value)
    }
}

impl From<QuoteSentEvent> for WebhookEvent {
    fn from(value: QuoteSentEvent) -> Self {
        Self::QuoteSent(value)
    }
}

impl From<RefundFailedEvent> for WebhookEvent {
    fn from(value: RefundFailedEvent) -> Self {
        Self::RefundFailed(value)
    }
}

impl From<RefundIssuedEvent> for WebhookEvent {
    fn from(value: RefundIssuedEvent) -> Self {
        Self::RefundIssued(value)
    }
}

impl From<RefundSettledEvent> for WebhookEvent {
    fn from(value: RefundSettledEvent) -> Self {
        Self::RefundSettled(value)
    }
}

impl From<RetentionContactRequestedEvent> for WebhookEvent {
    fn from(value: RetentionContactRequestedEvent) -> Self {
        Self::RetentionContactRequested(value)
    }
}

impl From<RetentionSessionCompletedEvent> for WebhookEvent {
    fn from(value: RetentionSessionCompletedEvent) -> Self {
        Self::RetentionSessionCompleted(value)
    }
}

impl From<SpendLimitClearedEvent> for WebhookEvent {
    fn from(value: SpendLimitClearedEvent) -> Self {
        Self::SpendLimitCleared(value)
    }
}

impl From<SpendLimitReachedEvent> for WebhookEvent {
    fn from(value: SpendLimitReachedEvent) -> Self {
        Self::SpendLimitReached(value)
    }
}

impl From<SpendLimitThresholdReachedEvent> for WebhookEvent {
    fn from(value: SpendLimitThresholdReachedEvent) -> Self {
        Self::SpendLimitThresholdReached(value)
    }
}

impl From<SubscriptionCancelledEvent> for WebhookEvent {
    fn from(value: SubscriptionCancelledEvent) -> Self {
        Self::SubscriptionCancelled(value)
    }
}

impl From<SubscriptionCreatedEvent> for WebhookEvent {
    fn from(value: SubscriptionCreatedEvent) -> Self {
        Self::SubscriptionCreated(value)
    }
}

impl From<SubscriptionEndedEvent> for WebhookEvent {
    fn from(value: SubscriptionEndedEvent) -> Self {
        Self::SubscriptionEnded(value)
    }
}

impl From<SubscriptionPriceChangeAppliedEvent> for WebhookEvent {
    fn from(value: SubscriptionPriceChangeAppliedEvent) -> Self {
        Self::SubscriptionPriceChangeApplied(value)
    }
}

impl From<SubscriptionPriceChangeScheduledEvent> for WebhookEvent {
    fn from(value: SubscriptionPriceChangeScheduledEvent) -> Self {
        Self::SubscriptionPriceChangeScheduled(value)
    }
}

impl From<SubscriptionPriceChangeWithdrawnEvent> for WebhookEvent {
    fn from(value: SubscriptionPriceChangeWithdrawnEvent) -> Self {
        Self::SubscriptionPriceChangeWithdrawn(value)
    }
}

impl From<SubscriptionRenewalUpcomingEvent> for WebhookEvent {
    fn from(value: SubscriptionRenewalUpcomingEvent) -> Self {
        Self::SubscriptionRenewalUpcoming(value)
    }
}

impl From<SubscriptionTrialEndedEvent> for WebhookEvent {
    fn from(value: SubscriptionTrialEndedEvent) -> Self {
        Self::SubscriptionTrialEnded(value)
    }
}

impl From<SubscriptionTrialEndingSoonEvent> for WebhookEvent {
    fn from(value: SubscriptionTrialEndingSoonEvent) -> Self {
        Self::SubscriptionTrialEndingSoon(value)
    }
}

impl From<SubscriptionUpdatedEvent> for WebhookEvent {
    fn from(value: SubscriptionUpdatedEvent) -> Self {
        Self::SubscriptionUpdated(value)
    }
}

impl From<WalletAutoTopUpCapReachedEvent> for WebhookEvent {
    fn from(value: WalletAutoTopUpCapReachedEvent) -> Self {
        Self::WalletAutoTopUpCapReached(value)
    }
}

impl From<WalletAutoTopUpConsentChangedEvent> for WebhookEvent {
    fn from(value: WalletAutoTopUpConsentChangedEvent) -> Self {
        Self::WalletAutoTopUpConsentChanged(value)
    }
}

impl From<WalletAutoTopUpFailedEvent> for WebhookEvent {
    fn from(value: WalletAutoTopUpFailedEvent) -> Self {
        Self::WalletAutoTopUpFailed(value)
    }
}

impl From<WalletAutoTopUpSuspendedEvent> for WebhookEvent {
    fn from(value: WalletAutoTopUpSuspendedEvent) -> Self {
        Self::WalletAutoTopUpSuspended(value)
    }
}

impl From<WalletBalanceLowEvent> for WebhookEvent {
    fn from(value: WalletBalanceLowEvent) -> Self {
        Self::WalletBalanceLow(value)
    }
}

impl From<WalletCreditRecoveredEvent> for WebhookEvent {
    fn from(value: WalletCreditRecoveredEvent) -> Self {
        Self::WalletCreditRecovered(value)
    }
}

impl From<WalletCreditUnrecoveredEvent> for WebhookEvent {
    fn from(value: WalletCreditUnrecoveredEvent) -> Self {
        Self::WalletCreditUnrecovered(value)
    }
}

impl From<WalletDebitedEvent> for WebhookEvent {
    fn from(value: WalletDebitedEvent) -> Self {
        Self::WalletDebited(value)
    }
}

impl From<WalletDepletedEvent> for WebhookEvent {
    fn from(value: WalletDepletedEvent) -> Self {
        Self::WalletDepleted(value)
    }
}

impl From<WalletFundedEvent> for WebhookEvent {
    fn from(value: WalletFundedEvent) -> Self {
        Self::WalletFunded(value)
    }
}

impl From<WalletRecoveredEvent> for WebhookEvent {
    fn from(value: WalletRecoveredEvent) -> Self {
        Self::WalletRecovered(value)
    }
}

impl Serialize for WebhookEvent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::AddonArchived(value) => {
                codec::internally_tagged(serializer, "type", "addon.archived", value)
            }
            Self::AddonCreated(value) => {
                codec::internally_tagged(serializer, "type", "addon.created", value)
            }
            Self::AddonUpdated(value) => {
                codec::internally_tagged(serializer, "type", "addon.updated", value)
            }
            Self::AlertTriggered(value) => {
                codec::internally_tagged(serializer, "type", "alert.triggered", value)
            }
            Self::CheckoutSessionPaymentKeptAsCredit(value) => codec::internally_tagged(
                serializer,
                "type",
                "checkout_session.payment_kept_as_credit",
                value,
            ),
            Self::CouponArchived(value) => {
                codec::internally_tagged(serializer, "type", "coupon.archived", value)
            }
            Self::CouponCreated(value) => {
                codec::internally_tagged(serializer, "type", "coupon.created", value)
            }
            Self::CouponUpdated(value) => {
                codec::internally_tagged(serializer, "type", "coupon.updated", value)
            }
            Self::CreditGrantExpired(value) => {
                codec::internally_tagged(serializer, "type", "credit_grant.expired", value)
            }
            Self::CreditGrantUpdated(value) => {
                codec::internally_tagged(serializer, "type", "credit_grant.updated", value)
            }
            Self::CreditNoteCreated(value) => {
                codec::internally_tagged(serializer, "type", "credit_note.created", value)
            }
            Self::CreditNoteFinalized(value) => {
                codec::internally_tagged(serializer, "type", "credit_note.finalized", value)
            }
            Self::CreditNoteVoided(value) => {
                codec::internally_tagged(serializer, "type", "credit_note.voided", value)
            }
            Self::CustomerCreated(value) => {
                codec::internally_tagged(serializer, "type", "customer.created", value)
            }
            Self::CustomerUpdated(value) => {
                codec::internally_tagged(serializer, "type", "customer.updated", value)
            }
            Self::CustomerSignalEscalated(value) => {
                codec::internally_tagged(serializer, "type", "customer_signal.escalated", value)
            }
            Self::CustomerSignalRaised(value) => {
                codec::internally_tagged(serializer, "type", "customer_signal.raised", value)
            }
            Self::CustomerSignalResolved(value) => {
                codec::internally_tagged(serializer, "type", "customer_signal.resolved", value)
            }
            Self::EntitlementLimitReached(value) => {
                codec::internally_tagged(serializer, "type", "entitlement.limit_reached", value)
            }
            Self::EntitlementOverrideEnded(value) => {
                codec::internally_tagged(serializer, "type", "entitlement.override_ended", value)
            }
            Self::EntitlementOverrideEndingSoon(value) => codec::internally_tagged(
                serializer,
                "type",
                "entitlement.override_ending_soon",
                value,
            ),
            Self::EntitlementUsageThresholdReached(value) => codec::internally_tagged(
                serializer,
                "type",
                "entitlement.usage_threshold_reached",
                value,
            ),
            Self::FeatureRequestCreated(value) => {
                codec::internally_tagged(serializer, "type", "feature_request.created", value)
            }
            Self::FeatureRequestResolved(value) => {
                codec::internally_tagged(serializer, "type", "feature_request.resolved", value)
            }
            Self::InvoiceAccountingPdfGenerated(value) => codec::internally_tagged(
                serializer,
                "type",
                "invoice.accounting_pdf_generated",
                value,
            ),
            Self::InvoiceClosed(value) => {
                codec::internally_tagged(serializer, "type", "invoice.closed", value)
            }
            Self::InvoiceConsolidated(value) => {
                codec::internally_tagged(serializer, "type", "invoice.consolidated", value)
            }
            Self::InvoiceCreated(value) => {
                codec::internally_tagged(serializer, "type", "invoice.created", value)
            }
            Self::InvoiceDeleted(value) => {
                codec::internally_tagged(serializer, "type", "invoice.deleted", value)
            }
            Self::InvoiceFinalizeFailed(value) => {
                codec::internally_tagged(serializer, "type", "invoice.finalize_failed", value)
            }
            Self::InvoiceFinalized(value) => {
                codec::internally_tagged(serializer, "type", "invoice.finalized", value)
            }
            Self::InvoiceMarkedUncollectible(value) => {
                codec::internally_tagged(serializer, "type", "invoice.marked_uncollectible", value)
            }
            Self::InvoicePaid(value) => {
                codec::internally_tagged(serializer, "type", "invoice.paid", value)
            }
            Self::InvoiceVoided(value) => {
                codec::internally_tagged(serializer, "type", "invoice.voided", value)
            }
            Self::MetricArchived(value) => {
                codec::internally_tagged(serializer, "type", "metric.archived", value)
            }
            Self::MetricCreated(value) => {
                codec::internally_tagged(serializer, "type", "metric.created", value)
            }
            Self::MetricUpdated(value) => {
                codec::internally_tagged(serializer, "type", "metric.updated", value)
            }
            Self::OfferApplied(value) => {
                codec::internally_tagged(serializer, "type", "offer.applied", value)
            }
            Self::OfferGrantEnded(value) => {
                codec::internally_tagged(serializer, "type", "offer.grant_ended", value)
            }
            Self::PaymentFailed(value) => {
                codec::internally_tagged(serializer, "type", "payment.failed", value)
            }
            Self::PaymentReinstated(value) => {
                codec::internally_tagged(serializer, "type", "payment.reinstated", value)
            }
            Self::PaymentReversed(value) => {
                codec::internally_tagged(serializer, "type", "payment.reversed", value)
            }
            Self::PaymentSucceeded(value) => {
                codec::internally_tagged(serializer, "type", "payment.succeeded", value)
            }
            Self::PlanArchived(value) => {
                codec::internally_tagged(serializer, "type", "plan.archived", value)
            }
            Self::PlanCreated(value) => {
                codec::internally_tagged(serializer, "type", "plan.created", value)
            }
            Self::PlanPublished(value) => {
                codec::internally_tagged(serializer, "type", "plan.published", value)
            }
            Self::ProductArchived(value) => {
                codec::internally_tagged(serializer, "type", "product.archived", value)
            }
            Self::ProductCreated(value) => {
                codec::internally_tagged(serializer, "type", "product.created", value)
            }
            Self::ProductUpdated(value) => {
                codec::internally_tagged(serializer, "type", "product.updated", value)
            }
            Self::QuoteAccepted(value) => {
                codec::internally_tagged(serializer, "type", "quote.accepted", value)
            }
            Self::QuoteCancelled(value) => {
                codec::internally_tagged(serializer, "type", "quote.cancelled", value)
            }
            Self::QuoteConversionFailed(value) => {
                codec::internally_tagged(serializer, "type", "quote.conversion_failed", value)
            }
            Self::QuoteConverted(value) => {
                codec::internally_tagged(serializer, "type", "quote.converted", value)
            }
            Self::QuoteDeclined(value) => {
                codec::internally_tagged(serializer, "type", "quote.declined", value)
            }
            Self::QuoteExpired(value) => {
                codec::internally_tagged(serializer, "type", "quote.expired", value)
            }
            Self::QuoteSent(value) => {
                codec::internally_tagged(serializer, "type", "quote.sent", value)
            }
            Self::RefundFailed(value) => {
                codec::internally_tagged(serializer, "type", "refund.failed", value)
            }
            Self::RefundIssued(value) => {
                codec::internally_tagged(serializer, "type", "refund.issued", value)
            }
            Self::RefundSettled(value) => {
                codec::internally_tagged(serializer, "type", "refund.settled", value)
            }
            Self::RetentionContactRequested(value) => {
                codec::internally_tagged(serializer, "type", "retention.contact_requested", value)
            }
            Self::RetentionSessionCompleted(value) => {
                codec::internally_tagged(serializer, "type", "retention.session_completed", value)
            }
            Self::SpendLimitCleared(value) => {
                codec::internally_tagged(serializer, "type", "spend_limit.cleared", value)
            }
            Self::SpendLimitReached(value) => {
                codec::internally_tagged(serializer, "type", "spend_limit.reached", value)
            }
            Self::SpendLimitThresholdReached(value) => {
                codec::internally_tagged(serializer, "type", "spend_limit.threshold_reached", value)
            }
            Self::SubscriptionCancelled(value) => {
                codec::internally_tagged(serializer, "type", "subscription.cancelled", value)
            }
            Self::SubscriptionCreated(value) => {
                codec::internally_tagged(serializer, "type", "subscription.created", value)
            }
            Self::SubscriptionEnded(value) => {
                codec::internally_tagged(serializer, "type", "subscription.ended", value)
            }
            Self::SubscriptionPriceChangeApplied(value) => codec::internally_tagged(
                serializer,
                "type",
                "subscription.price_change.applied",
                value,
            ),
            Self::SubscriptionPriceChangeScheduled(value) => codec::internally_tagged(
                serializer,
                "type",
                "subscription.price_change.scheduled",
                value,
            ),
            Self::SubscriptionPriceChangeWithdrawn(value) => codec::internally_tagged(
                serializer,
                "type",
                "subscription.price_change.withdrawn",
                value,
            ),
            Self::SubscriptionRenewalUpcoming(value) => {
                codec::internally_tagged(serializer, "type", "subscription.renewal_upcoming", value)
            }
            Self::SubscriptionTrialEnded(value) => {
                codec::internally_tagged(serializer, "type", "subscription.trial_ended", value)
            }
            Self::SubscriptionTrialEndingSoon(value) => codec::internally_tagged(
                serializer,
                "type",
                "subscription.trial_ending_soon",
                value,
            ),
            Self::SubscriptionUpdated(value) => {
                codec::internally_tagged(serializer, "type", "subscription.updated", value)
            }
            Self::WalletAutoTopUpCapReached(value) => codec::internally_tagged(
                serializer,
                "type",
                "wallet.auto_top_up_cap_reached",
                value,
            ),
            Self::WalletAutoTopUpConsentChanged(value) => codec::internally_tagged(
                serializer,
                "type",
                "wallet.auto_top_up_consent_changed",
                value,
            ),
            Self::WalletAutoTopUpFailed(value) => {
                codec::internally_tagged(serializer, "type", "wallet.auto_top_up_failed", value)
            }
            Self::WalletAutoTopUpSuspended(value) => {
                codec::internally_tagged(serializer, "type", "wallet.auto_top_up_suspended", value)
            }
            Self::WalletBalanceLow(value) => {
                codec::internally_tagged(serializer, "type", "wallet.balance_low", value)
            }
            Self::WalletCreditRecovered(value) => {
                codec::internally_tagged(serializer, "type", "wallet.credit_recovered", value)
            }
            Self::WalletCreditUnrecovered(value) => {
                codec::internally_tagged(serializer, "type", "wallet.credit_unrecovered", value)
            }
            Self::WalletDebited(value) => {
                codec::internally_tagged(serializer, "type", "wallet.debited", value)
            }
            Self::WalletDepleted(value) => {
                codec::internally_tagged(serializer, "type", "wallet.depleted", value)
            }
            Self::WalletFunded(value) => {
                codec::internally_tagged(serializer, "type", "wallet.funded", value)
            }
            Self::WalletRecovered(value) => {
                codec::internally_tagged(serializer, "type", "wallet.recovered", value)
            }
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for WebhookEvent {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "addon.archived" => Self::AddonArchived(codec::from_value(value)?),
            "addon.created" => Self::AddonCreated(codec::from_value(value)?),
            "addon.updated" => Self::AddonUpdated(codec::from_value(value)?),
            "alert.triggered" => Self::AlertTriggered(codec::from_value(value)?),
            "checkout_session.payment_kept_as_credit" => {
                Self::CheckoutSessionPaymentKeptAsCredit(codec::from_value(value)?)
            }
            "coupon.archived" => Self::CouponArchived(codec::from_value(value)?),
            "coupon.created" => Self::CouponCreated(codec::from_value(value)?),
            "coupon.updated" => Self::CouponUpdated(codec::from_value(value)?),
            "credit_grant.expired" => Self::CreditGrantExpired(codec::from_value(value)?),
            "credit_grant.updated" => Self::CreditGrantUpdated(codec::from_value(value)?),
            "credit_note.created" => Self::CreditNoteCreated(codec::from_value(value)?),
            "credit_note.finalized" => Self::CreditNoteFinalized(codec::from_value(value)?),
            "credit_note.voided" => Self::CreditNoteVoided(codec::from_value(value)?),
            "customer.created" => Self::CustomerCreated(codec::from_value(value)?),
            "customer.updated" => Self::CustomerUpdated(codec::from_value(value)?),
            "customer_signal.escalated" => Self::CustomerSignalEscalated(codec::from_value(value)?),
            "customer_signal.raised" => Self::CustomerSignalRaised(codec::from_value(value)?),
            "customer_signal.resolved" => Self::CustomerSignalResolved(codec::from_value(value)?),
            "entitlement.limit_reached" => Self::EntitlementLimitReached(codec::from_value(value)?),
            "entitlement.override_ended" => {
                Self::EntitlementOverrideEnded(codec::from_value(value)?)
            }
            "entitlement.override_ending_soon" => {
                Self::EntitlementOverrideEndingSoon(codec::from_value(value)?)
            }
            "entitlement.usage_threshold_reached" => {
                Self::EntitlementUsageThresholdReached(codec::from_value(value)?)
            }
            "feature_request.created" => Self::FeatureRequestCreated(codec::from_value(value)?),
            "feature_request.resolved" => Self::FeatureRequestResolved(codec::from_value(value)?),
            "invoice.accounting_pdf_generated" => {
                Self::InvoiceAccountingPdfGenerated(codec::from_value(value)?)
            }
            "invoice.closed" => Self::InvoiceClosed(codec::from_value(value)?),
            "invoice.consolidated" => Self::InvoiceConsolidated(codec::from_value(value)?),
            "invoice.created" => Self::InvoiceCreated(codec::from_value(value)?),
            "invoice.deleted" => Self::InvoiceDeleted(codec::from_value(value)?),
            "invoice.finalize_failed" => Self::InvoiceFinalizeFailed(codec::from_value(value)?),
            "invoice.finalized" => Self::InvoiceFinalized(codec::from_value(value)?),
            "invoice.marked_uncollectible" => {
                Self::InvoiceMarkedUncollectible(codec::from_value(value)?)
            }
            "invoice.paid" => Self::InvoicePaid(codec::from_value(value)?),
            "invoice.voided" => Self::InvoiceVoided(codec::from_value(value)?),
            "metric.archived" => Self::MetricArchived(codec::from_value(value)?),
            "metric.created" => Self::MetricCreated(codec::from_value(value)?),
            "metric.updated" => Self::MetricUpdated(codec::from_value(value)?),
            "offer.applied" => Self::OfferApplied(codec::from_value(value)?),
            "offer.grant_ended" => Self::OfferGrantEnded(codec::from_value(value)?),
            "payment.failed" => Self::PaymentFailed(codec::from_value(value)?),
            "payment.reinstated" => Self::PaymentReinstated(codec::from_value(value)?),
            "payment.reversed" => Self::PaymentReversed(codec::from_value(value)?),
            "payment.succeeded" => Self::PaymentSucceeded(codec::from_value(value)?),
            "plan.archived" => Self::PlanArchived(codec::from_value(value)?),
            "plan.created" => Self::PlanCreated(codec::from_value(value)?),
            "plan.published" => Self::PlanPublished(codec::from_value(value)?),
            "product.archived" => Self::ProductArchived(codec::from_value(value)?),
            "product.created" => Self::ProductCreated(codec::from_value(value)?),
            "product.updated" => Self::ProductUpdated(codec::from_value(value)?),
            "quote.accepted" => Self::QuoteAccepted(codec::from_value(value)?),
            "quote.cancelled" => Self::QuoteCancelled(codec::from_value(value)?),
            "quote.conversion_failed" => Self::QuoteConversionFailed(codec::from_value(value)?),
            "quote.converted" => Self::QuoteConverted(codec::from_value(value)?),
            "quote.declined" => Self::QuoteDeclined(codec::from_value(value)?),
            "quote.expired" => Self::QuoteExpired(codec::from_value(value)?),
            "quote.sent" => Self::QuoteSent(codec::from_value(value)?),
            "refund.failed" => Self::RefundFailed(codec::from_value(value)?),
            "refund.issued" => Self::RefundIssued(codec::from_value(value)?),
            "refund.settled" => Self::RefundSettled(codec::from_value(value)?),
            "retention.contact_requested" => {
                Self::RetentionContactRequested(codec::from_value(value)?)
            }
            "retention.session_completed" => {
                Self::RetentionSessionCompleted(codec::from_value(value)?)
            }
            "spend_limit.cleared" => Self::SpendLimitCleared(codec::from_value(value)?),
            "spend_limit.reached" => Self::SpendLimitReached(codec::from_value(value)?),
            "spend_limit.threshold_reached" => {
                Self::SpendLimitThresholdReached(codec::from_value(value)?)
            }
            "subscription.cancelled" => Self::SubscriptionCancelled(codec::from_value(value)?),
            "subscription.created" => Self::SubscriptionCreated(codec::from_value(value)?),
            "subscription.ended" => Self::SubscriptionEnded(codec::from_value(value)?),
            "subscription.price_change.applied" => {
                Self::SubscriptionPriceChangeApplied(codec::from_value(value)?)
            }
            "subscription.price_change.scheduled" => {
                Self::SubscriptionPriceChangeScheduled(codec::from_value(value)?)
            }
            "subscription.price_change.withdrawn" => {
                Self::SubscriptionPriceChangeWithdrawn(codec::from_value(value)?)
            }
            "subscription.renewal_upcoming" => {
                Self::SubscriptionRenewalUpcoming(codec::from_value(value)?)
            }
            "subscription.trial_ended" => Self::SubscriptionTrialEnded(codec::from_value(value)?),
            "subscription.trial_ending_soon" => {
                Self::SubscriptionTrialEndingSoon(codec::from_value(value)?)
            }
            "subscription.updated" => Self::SubscriptionUpdated(codec::from_value(value)?),
            "wallet.auto_top_up_cap_reached" => {
                Self::WalletAutoTopUpCapReached(codec::from_value(value)?)
            }
            "wallet.auto_top_up_consent_changed" => {
                Self::WalletAutoTopUpConsentChanged(codec::from_value(value)?)
            }
            "wallet.auto_top_up_failed" => Self::WalletAutoTopUpFailed(codec::from_value(value)?),
            "wallet.auto_top_up_suspended" => {
                Self::WalletAutoTopUpSuspended(codec::from_value(value)?)
            }
            "wallet.balance_low" => Self::WalletBalanceLow(codec::from_value(value)?),
            "wallet.credit_recovered" => Self::WalletCreditRecovered(codec::from_value(value)?),
            "wallet.credit_unrecovered" => Self::WalletCreditUnrecovered(codec::from_value(value)?),
            "wallet.debited" => Self::WalletDebited(codec::from_value(value)?),
            "wallet.depleted" => Self::WalletDepleted(codec::from_value(value)?),
            "wallet.funded" => Self::WalletFunded(codec::from_value(value)?),
            "wallet.recovered" => Self::WalletRecovered(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
