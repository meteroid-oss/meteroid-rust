// this file is @generated
use super::credit_scope::CreditScope;

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseCredit {
    /// In the major unit of `currency`, as a decimal string.
    pub amount_decimal: rust_decimal::Decimal,

    pub currency: String,

    pub months: Option<i32>,

    pub scope: CreditScope,

    /// `credit`: names this variant of `PhasePromotion`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseCredit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount_decimal: rust_decimal::Decimal,
        currency: impl Into<String>,
        scope: impl Into<CreditScope>,
    ) -> Self {
        Self {
            amount_decimal,
            currency: currency.into(),
            months: None,
            scope: scope.into(),
            r#type: "credit".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(months.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseCredit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.optional("months")?;
        let field_3 = fields.required("scope")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            currency: field_1,
            months: field_2,
            scope: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseCredit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("scope", &self.scope)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseCredit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseCredit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
