// this file is @generated
use super::{
    credit_scope::CreditScope, offer_grant_id::OfferGrantId, offer_grant_window::OfferGrantWindow,
};

/// Promotional credit, spendable for the window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferCreditGrant {
    /// In the major unit of `currency`.
    pub amount_decimal: rust_decimal::Decimal,

    /// ISO 4217. A subscription in another currency is not given it when the offer is its plan's
    /// asked by default, and refused it when the offer is named or given by a code.
    pub currency: String,

    pub id: OfferGrantId,

    pub scope: CreditScope,

    /// `credit`: names this variant of `OfferGrant`.
    pub r#type: String,

    pub window: OfferGrantWindow,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferCreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_decimal: rust_decimal::Decimal,
        currency: impl Into<String>,
        id: impl Into<OfferGrantId>,
        scope: impl Into<CreditScope>,
        window: OfferGrantWindow,
    ) -> Self {
        Self {
            amount_decimal,
            currency: currency.into(),
            id: id.into(),
            scope: scope.into(),
            r#type: "credit".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferCreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("scope")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            currency: field_1,
            id: field_2,
            scope: field_3,
            r#type: field_4,
            window: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferCreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        out.put("currency", &self.currency)?;
        out.put("id", &self.id)?;
        out.put("scope", &self.scope)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferCreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferCreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
