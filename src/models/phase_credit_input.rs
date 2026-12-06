// this file is @generated
use super::credit_scope::CreditScope;

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseCreditInput {
    /// Positive, in the major unit of `currency`, as a decimal string.
    pub amount_decimal: rust_decimal::Decimal,

    /// ISO 4217.
    pub currency: String,

    /// How long it is spendable; the whole phase when left out.
    pub months: Option<Option<i32>>,

    /// `customer` when left out.
    pub scope: Option<Option<CreditScope>>,

    /// `credit`: names this variant of `PhasePromotionInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseCreditInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_decimal: rust_decimal::Decimal, currency: impl Into<String>) -> Self {
        Self {
            amount_decimal,
            currency: currency.into(),
            months: None,
            scope: None,
            r#type: "credit".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(Some(months.into()));
        self
    }

    /// Sends `months` as `null`, clearing it.
    #[must_use]
    pub fn clear_months(mut self) -> Self {
        self.months = Some(None);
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

impl crate::models::codec::Decode for PhaseCreditInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.nullable("months")?;
        let field_3 = fields.nullable("scope")?;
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

impl crate::models::codec::Encode for PhaseCreditInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        crate::models::codec::put_some(out, "scope", &self.scope)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseCreditInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseCreditInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
