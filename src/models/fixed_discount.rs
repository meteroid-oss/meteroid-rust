// this file is @generated

/// An amount off each invoice it discounts, in the subscription's currency.
#[derive(Clone, Debug, PartialEq)]
pub struct FixedDiscount {
    /// Positive, in the major unit of `currency`.
    pub amount_decimal: rust_decimal::Decimal,

    /// The amount in other currencies, by ISO 4217 code: a subscription in a currency with no amount is not given it.
    pub amounts_decimal: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// ISO 4217.
    pub currency: String,

    /// `fixed`: names this variant of `CouponDiscount`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FixedDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_decimal: rust_decimal::Decimal, currency: impl Into<String>) -> Self {
        Self {
            amount_decimal,
            amounts_decimal: None,
            currency: currency.into(),
            r#type: "fixed".into(),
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
}

impl crate::models::codec::Decode for FixedDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("amounts_decimal")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            amounts_decimal: field_1,
            currency: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FixedDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "amounts_decimal", &self.amounts_decimal)?;
        out.put("currency", &self.currency)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FixedDiscount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FixedDiscount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
