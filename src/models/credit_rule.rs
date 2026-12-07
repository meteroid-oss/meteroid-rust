// this file is @generated
use super::at_zero::AtZero;

/// The rule in effect for usage priced in one credit unit: the version's own, or the one a feature
/// counted from the unit sets with its `at_limit` (`allow_and_bill` keeps the version's cap on
/// the unit). A customer's wallet can override it.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditRule {
    /// What the usage does once the credit runs out.
    pub at_zero: AtZero,

    /// `allow_and_bill` only: credits invoiced past zero per billing period, then refused;
    /// absent: no cap.
    pub cap: Option<rust_decimal::Decimal>,

    /// The credit unit, by code.
    pub credit_unit: String,

    /// The feature counted from the unit that sets the rule, by code; absent: the version's own.
    pub set_by: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditRule {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(at_zero: impl Into<AtZero>, credit_unit: impl Into<String>) -> Self {
        Self {
            at_zero: at_zero.into(),
            cap: None,
            credit_unit: credit_unit.into(),
            set_by: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cap`.
    #[must_use]
    pub fn cap(mut self, cap: impl Into<rust_decimal::Decimal>) -> Self {
        self.cap = Some(cap.into());
        self
    }

    /// Sets `set_by`.
    #[must_use]
    pub fn set_by(mut self, set_by: impl Into<String>) -> Self {
        self.set_by = Some(set_by.into());
        self
    }
}

impl crate::models::codec::Decode for CreditRule {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("at_zero")?;
        let field_1 = fields.optional("cap")?;
        let field_2 = fields.required("credit_unit")?;
        let field_3 = fields.optional("set_by")?;
        let rest = fields.rest()?;
        Ok(Self {
            at_zero: field_0,
            cap: field_1,
            credit_unit: field_2,
            set_by: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditRule {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("at_zero", &self.at_zero)?;
        crate::models::codec::put_some(out, "cap", &self.cap)?;
        out.put("credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "set_by", &self.set_by)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditRule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditRule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
