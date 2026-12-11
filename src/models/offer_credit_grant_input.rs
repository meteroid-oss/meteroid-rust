// this file is @generated
use super::{credit_scope::CreditScope, offer_grant_window_input::OfferGrantWindowInput};

/// Promotional credit for the window, as written.
#[derive(Clone, Debug, PartialEq)]
pub struct OfferCreditGrantInput {
    /// Positive, in the major unit of `currency`.
    pub amount_decimal: rust_decimal::Decimal,

    /// The amount in other currencies, by ISO 4217 code: a subscription in a currency with no amount is not given it.
    pub amounts_decimal: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// ISO 4217.
    pub currency: String,

    /// `customer` when left out.
    pub scope: Option<Option<CreditScope>>,

    /// `credit`: names this variant of `OfferGrantInput`.
    pub r#type: String,

    pub window: OfferGrantWindowInput,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferCreditGrantInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_decimal: rust_decimal::Decimal,
        currency: impl Into<String>,
        window: OfferGrantWindowInput,
    ) -> Self {
        Self {
            amount_decimal,
            amounts_decimal: None,
            currency: currency.into(),
            scope: None,
            r#type: "credit".into(),
            window,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `amounts_decimal`.
    #[must_use]
    pub fn amounts_decimal(
        mut self,
        amounts_decimal: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.amounts_decimal = Some(amounts_decimal.into());
        self
    }

    /// Sets `scope`.
    #[must_use]
    pub fn scope(mut self, scope: impl Into<CreditScope>) -> Self {
        self.scope = Some(Some(scope.into()));
        self
    }

    /// Sends `scope` as `null`, clearing it.
    #[must_use]
    pub fn clear_scope(mut self) -> Self {
        self.scope = Some(None);
        self
    }
}

impl crate::models::codec::Decode for OfferCreditGrantInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("amounts_decimal")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.nullable("scope")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.required("window")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            amounts_decimal: field_1,
            currency: field_2,
            scope: field_3,
            r#type: field_4,
            window: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferCreditGrantInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "amounts_decimal", &self.amounts_decimal)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "scope", &self.scope)?;
        out.put("type", &self.r#type)?;
        out.put("window", &self.window)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferCreditGrantInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferCreditGrantInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
