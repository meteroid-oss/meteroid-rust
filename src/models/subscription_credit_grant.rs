// this file is @generated
use super::{
    credit_grant_id::CreditGrantId, credit_scope::CreditScope, grant_dates::GrantDates,
    offer_grant_id::OfferGrantId, offer_grant_source::OfferGrantSource,
    offer_grant_window::OfferGrantWindow, subscription_grant_status::SubscriptionGrantStatus,
};

/// A credit grant on the subscription.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionCreditGrant {
    /// In the major unit of `currency`.
    pub amount_decimal: rust_decimal::Decimal,

    /// The amount in other currencies, by ISO 4217 code: a subscription in a currency with no amount is not given it.
    pub amounts_decimal: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    pub applied_at: chrono::DateTime<chrono::Utc>,

    /// The credit grant funded; null until the subscription starts.
    pub credit_grant: Option<CreditGrantId>,

    /// ISO 4217.
    pub currency: String,

    pub dates: GrantDates,

    /// The offer's grant.
    pub id: OfferGrantId,

    pub scope: CreditScope,

    pub source: OfferGrantSource,

    pub status: SubscriptionGrantStatus,

    /// `credit`: names this variant of `SubscriptionGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_decimal: rust_decimal::Decimal,
        applied_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        dates: GrantDates,
        id: impl Into<OfferGrantId>,
        scope: impl Into<CreditScope>,
        source: OfferGrantSource,
        status: impl Into<SubscriptionGrantStatus>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            amount_decimal,
            amounts_decimal: None,
            applied_at,
            credit_grant: None,
            currency: currency.into(),
            dates,
            id: id.into(),
            scope: scope.into(),
            source,
            status: status.into(),
            r#type: "credit".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionCreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("amounts_decimal")?;
        let field_2 = fields.required("applied_at")?;
        let field_3 = fields.optional("credit_grant")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.required("dates")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("scope")?;
        let field_8 = fields.required("source")?;
        let field_9 = fields.required("status")?;
        let field_10 = fields.required("type")?;
        let field_11 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            amounts_decimal: field_1,
            applied_at: field_2,
            credit_grant: field_3,
            currency: field_4,
            dates: field_5,
            id: field_6,
            scope: field_7,
            source: field_8,
            status: field_9,
            r#type: field_10,
            window: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "amounts_decimal", &self.amounts_decimal)?;
        out.put("applied_at", &self.applied_at)?;
        out.put("credit_grant", &self.credit_grant)?;
        out.put("currency", &self.currency)?;
        out.put("dates", &self.dates)?;
        out.put("id", &self.id)?;
        out.put("scope", &self.scope)?;
        out.put("source", &self.source)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
