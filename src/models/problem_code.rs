// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What went wrong. New codes may be added without a new `Meteroid-Version`: read a code you do
/// not know by its HTTP status.
///
/// - `invalid_request`: 400. The request could not be read: malformed JSON, a wrong type, an unknown parameter value.
/// - `validation_failed`: 422. The request was read but a field or parameter is refused: see `errors`.
/// - `not_expressible`: 422. The model cannot express what was asked (a flat price on seats, arrears seats…); `errors` names the field.
/// - `not_found`: 404. The resource, or one the request names, does not exist.
/// - `code_taken`: 409. The `code` or `external_id` is used by another resource of the same kind.
/// - `already_exists`: 409. The resource already exists.
/// - `conflict`: 409. The resource's state refuses the change: read `detail`.
/// - `invoice_not_draft`: 409. Only a draft takes this; the invoice is issued, paid, void or written off. Correct an issued invoice with a credit note.
/// - `invoice_not_finalized`: 409. Only an issued invoice takes this: finalize the draft first.
/// - `customer_has_live_subscriptions`: 409. The customer has an active, trialing or pending subscription: cancel it before archiving the customer.
/// - `subscription_ended`: 409. The subscription is cancelled, completed or aborted: it takes no more changes.
/// - `subscription_change_pending`: 409. A change is already scheduled, or a plan change awaits payment: revoke it, or let its checkout complete or expire.
/// - `plan_not_published`: 409. The plan has no published version, or the version asked is its draft: publish it (`POST /api/v2/plans/{id_or_code}/draft/publish`).
/// - `no_draft`: 409. The plan has no draft.
/// - `resource_required`: 422. The feature applies per resource and the request names none.
/// - `stale_set`: 409. The count `set` is older than the operations kept: later adds are unknown.
/// - `key_taken`: 409. A resource type's key is held by another type.
/// - `resource_limit_reached`: 409. The customer holds as many stored resources of the type as allowed.
/// - `credit_rule_disagreement`: 422. Features counted from one credit unit choose alike what usage past zero in the unit does: the request's choice is not another feature's.
/// - `credit_overage_unpriced`: 422. Usage past zero in a credit unit would be invoiced at no money: it has no overage price and the credit unit no value in its currency. Set either, or deny access at zero.
/// - `credit_deny_needs_enterprise`: 422. Deny access at zero on a limit counted from credits needs the Enterprise edition.
/// - `when_refused`: 422. The change cannot take effect at `when`: an immediate downgrade, a date where only now or the period's end are allowed…
/// - `payment_declined`: 402. The provider declined the charge; nothing was charged. `detail` says why, fit to show the customer. The same payment method fails again: ask for another.
/// - `idempotency_key_reused`: 422. The `Idempotency-Key` was used with another request: use a new key.
/// - `idempotency_request_in_progress`: 409. The first request with this `Idempotency-Key` is still running: retry shortly.
/// - `idempotency_response_lost`: 409. The first request with this `Idempotency-Key` was applied but its response was lost. Read the resource for its result.
/// - `idempotency_response_not_kept`: 409. The first request with this `Idempotency-Key` was applied, but its response was not kept: it held a secret, or was larger than 512 KB. Read the resource by the problem's `id` (a secret has a read of its own); it never runs again.
/// - `idempotency_key_required`: 400. The operation moves money and requires an `Idempotency-Key`.
/// - `unsupported_version`: 400. `Meteroid-Version` is not a date from the first version to the latest.
/// - `unauthorized`: 401. The API key is missing, unknown or revoked.
/// - `token_expired`: 401. The client API's customer token is genuine but expired: mint another.
/// - `forbidden`: 403. The credentials may not do this: a scope, delegated access, an express organization.
/// - `feature_not_available`: 403. The feature is not in the organization's plan or edition, or is turned off.
/// - `rate_limited`: 429. Too many requests: retry after `Retry-After`.
/// - `payload_too_large`: 413. The request body is too large.
/// - `method_not_allowed`: 405. The path does not take this method.
/// - `unsupported_media_type`: 415. The body's `Content-Type` is not one the operation takes.
/// - `unavailable`: 503. A service the request needs is unavailable: retry later.
/// - `not_implemented`: 501. Not implemented in this deployment.
/// - `internal_error`: 500. Something failed on Meteroid's side: quote the `request_id` to support.
/// - `written_not_read_back`: 500. The write was made, but reading its result back failed: read the resource by the problem's `id` (when the write named one); a retry with the same `Idempotency-Key` answers this again and never writes twice.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum ProblemCode {
    /// 400. The request could not be read: malformed JSON, a wrong type, an unknown parameter value.
    InvalidRequest,
    /// 422. The request was read but a field or parameter is refused: see `errors`.
    ValidationFailed,
    /// 422. The model cannot express what was asked (a flat price on seats, arrears seats…); `errors` names the field.
    NotExpressible,
    /// 404. The resource, or one the request names, does not exist.
    NotFound,
    /// 409. The `code` or `external_id` is used by another resource of the same kind.
    CodeTaken,
    /// 409. The resource already exists.
    AlreadyExists,
    /// 409. The resource's state refuses the change: read `detail`.
    Conflict,
    /// 409. Only a draft takes this; the invoice is issued, paid, void or written off. Correct an issued invoice with a credit note.
    InvoiceNotDraft,
    /// 409. Only an issued invoice takes this: finalize the draft first.
    InvoiceNotFinalized,
    /// 409. The customer has an active, trialing or pending subscription: cancel it before archiving the customer.
    CustomerHasLiveSubscriptions,
    /// 409. The subscription is cancelled, completed or aborted: it takes no more changes.
    SubscriptionEnded,
    /// 409. A change is already scheduled, or a plan change awaits payment: revoke it, or let its checkout complete or expire.
    SubscriptionChangePending,
    /// 409. The plan has no published version, or the version asked is its draft: publish it (`POST /api/v2/plans/{id_or_code}/draft/publish`).
    PlanNotPublished,
    /// 409. The plan has no draft.
    NoDraft,
    /// 422. The feature applies per resource and the request names none.
    ResourceRequired,
    /// 409. The count `set` is older than the operations kept: later adds are unknown.
    StaleSet,
    /// 409. A resource type's key is held by another type.
    KeyTaken,
    /// 409. The customer holds as many stored resources of the type as allowed.
    ResourceLimitReached,
    /// 422. Features counted from one credit unit choose alike what usage past zero in the unit does: the request's choice is not another feature's.
    CreditRuleDisagreement,
    /// 422. Usage past zero in a credit unit would be invoiced at no money: it has no overage price and the credit unit no value in its currency. Set either, or deny access at zero.
    CreditOverageUnpriced,
    /// 422. Deny access at zero on a limit counted from credits needs the Enterprise edition.
    CreditDenyNeedsEnterprise,
    /// 422. The change cannot take effect at `when`: an immediate downgrade, a date where only now or the period's end are allowed…
    WhenRefused,
    /// 402. The provider declined the charge; nothing was charged. `detail` says why, fit to show the customer. The same payment method fails again: ask for another.
    PaymentDeclined,
    /// 422. The `Idempotency-Key` was used with another request: use a new key.
    IdempotencyKeyReused,
    /// 409. The first request with this `Idempotency-Key` is still running: retry shortly.
    IdempotencyRequestInProgress,
    /// 409. The first request with this `Idempotency-Key` was applied but its response was lost. Read the resource for its result.
    IdempotencyResponseLost,
    /// 409. The first request with this `Idempotency-Key` was applied, but its response was not kept: it held a secret, or was larger than 512 KB. Read the resource by the problem's `id` (a secret has a read of its own); it never runs again.
    IdempotencyResponseNotKept,
    /// 400. The operation moves money and requires an `Idempotency-Key`.
    IdempotencyKeyRequired,
    /// 400. `Meteroid-Version` is not a date from the first version to the latest.
    UnsupportedVersion,
    /// 401. The API key is missing, unknown or revoked.
    Unauthorized,
    /// 401. The client API's customer token is genuine but expired: mint another.
    TokenExpired,
    /// 403. The credentials may not do this: a scope, delegated access, an express organization.
    Forbidden,
    /// 403. The feature is not in the organization's plan or edition, or is turned off.
    FeatureNotAvailable,
    /// 429. Too many requests: retry after `Retry-After`.
    RateLimited,
    /// 413. The request body is too large.
    PayloadTooLarge,
    /// 405. The path does not take this method.
    MethodNotAllowed,
    /// 415. The body's `Content-Type` is not one the operation takes.
    UnsupportedMediaType,
    /// 503. A service the request needs is unavailable: retry later.
    Unavailable,
    /// 501. Not implemented in this deployment.
    NotImplemented,
    /// 500. Something failed on Meteroid's side: quote the `request_id` to support.
    InternalError,
    /// 500. The write was made, but reading its result back failed: read the resource by the problem's `id` (when the write named one); a retry with the same `Idempotency-Key` answers this again and never writes twice.
    WrittenNotReadBack,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl ProblemCode {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::ValidationFailed => "validation_failed",
            Self::NotExpressible => "not_expressible",
            Self::NotFound => "not_found",
            Self::CodeTaken => "code_taken",
            Self::AlreadyExists => "already_exists",
            Self::Conflict => "conflict",
            Self::InvoiceNotDraft => "invoice_not_draft",
            Self::InvoiceNotFinalized => "invoice_not_finalized",
            Self::CustomerHasLiveSubscriptions => "customer_has_live_subscriptions",
            Self::SubscriptionEnded => "subscription_ended",
            Self::SubscriptionChangePending => "subscription_change_pending",
            Self::PlanNotPublished => "plan_not_published",
            Self::NoDraft => "no_draft",
            Self::ResourceRequired => "resource_required",
            Self::StaleSet => "stale_set",
            Self::KeyTaken => "key_taken",
            Self::ResourceLimitReached => "resource_limit_reached",
            Self::CreditRuleDisagreement => "credit_rule_disagreement",
            Self::CreditOverageUnpriced => "credit_overage_unpriced",
            Self::CreditDenyNeedsEnterprise => "credit_deny_needs_enterprise",
            Self::WhenRefused => "when_refused",
            Self::PaymentDeclined => "payment_declined",
            Self::IdempotencyKeyReused => "idempotency_key_reused",
            Self::IdempotencyRequestInProgress => "idempotency_request_in_progress",
            Self::IdempotencyResponseLost => "idempotency_response_lost",
            Self::IdempotencyResponseNotKept => "idempotency_response_not_kept",
            Self::IdempotencyKeyRequired => "idempotency_key_required",
            Self::UnsupportedVersion => "unsupported_version",
            Self::Unauthorized => "unauthorized",
            Self::TokenExpired => "token_expired",
            Self::Forbidden => "forbidden",
            Self::FeatureNotAvailable => "feature_not_available",
            Self::RateLimited => "rate_limited",
            Self::PayloadTooLarge => "payload_too_large",
            Self::MethodNotAllowed => "method_not_allowed",
            Self::UnsupportedMediaType => "unsupported_media_type",
            Self::Unavailable => "unavailable",
            Self::NotImplemented => "not_implemented",
            Self::InternalError => "internal_error",
            Self::WrittenNotReadBack => "written_not_read_back",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for ProblemCode {
    fn from(value: &str) -> Self {
        match value {
            "invalid_request" => Self::InvalidRequest,
            "validation_failed" => Self::ValidationFailed,
            "not_expressible" => Self::NotExpressible,
            "not_found" => Self::NotFound,
            "code_taken" => Self::CodeTaken,
            "already_exists" => Self::AlreadyExists,
            "conflict" => Self::Conflict,
            "invoice_not_draft" => Self::InvoiceNotDraft,
            "invoice_not_finalized" => Self::InvoiceNotFinalized,
            "customer_has_live_subscriptions" => Self::CustomerHasLiveSubscriptions,
            "subscription_ended" => Self::SubscriptionEnded,
            "subscription_change_pending" => Self::SubscriptionChangePending,
            "plan_not_published" => Self::PlanNotPublished,
            "no_draft" => Self::NoDraft,
            "resource_required" => Self::ResourceRequired,
            "stale_set" => Self::StaleSet,
            "key_taken" => Self::KeyTaken,
            "resource_limit_reached" => Self::ResourceLimitReached,
            "credit_rule_disagreement" => Self::CreditRuleDisagreement,
            "credit_overage_unpriced" => Self::CreditOverageUnpriced,
            "credit_deny_needs_enterprise" => Self::CreditDenyNeedsEnterprise,
            "when_refused" => Self::WhenRefused,
            "payment_declined" => Self::PaymentDeclined,
            "idempotency_key_reused" => Self::IdempotencyKeyReused,
            "idempotency_request_in_progress" => Self::IdempotencyRequestInProgress,
            "idempotency_response_lost" => Self::IdempotencyResponseLost,
            "idempotency_response_not_kept" => Self::IdempotencyResponseNotKept,
            "idempotency_key_required" => Self::IdempotencyKeyRequired,
            "unsupported_version" => Self::UnsupportedVersion,
            "unauthorized" => Self::Unauthorized,
            "token_expired" => Self::TokenExpired,
            "forbidden" => Self::Forbidden,
            "feature_not_available" => Self::FeatureNotAvailable,
            "rate_limited" => Self::RateLimited,
            "payload_too_large" => Self::PayloadTooLarge,
            "method_not_allowed" => Self::MethodNotAllowed,
            "unsupported_media_type" => Self::UnsupportedMediaType,
            "unavailable" => Self::Unavailable,
            "not_implemented" => Self::NotImplemented,
            "internal_error" => Self::InternalError,
            "written_not_read_back" => Self::WrittenNotReadBack,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ProblemCode {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for ProblemCode {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for ProblemCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for ProblemCode {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for ProblemCode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for ProblemCode {
    fn encode(&self) -> String {
        self.to_string()
    }
}
