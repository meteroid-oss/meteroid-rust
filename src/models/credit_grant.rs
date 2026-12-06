// this file is @generated
use super::{expiry::Expiry, rollover::Rollover};

/// The credit one unit of a credit pack grants once paid.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditGrant {
    /// Positive, a decimal string in the price's currency (major unit), or in `credit_unit`
    /// when set.
    pub amount_decimal: rust_decimal::Decimal,

    /// The credit unit granted, by code or id; responses name it by code. Left out: credit in the
    /// price's currency.
    pub credit_unit: Option<String>,

    /// When the granted credit expires; none: never.
    pub expires_after: Option<Expiry>,

    /// The products whose charges the credit pays, by code or id; responses name them by code.
    /// Empty pays for any. Not for credit units.
    pub products: Option<Vec<String>>,

    /// What is left at expiry carried into a new grant; none: nothing carries.
    pub rollover: Option<Rollover>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_decimal: rust_decimal::Decimal) -> Self {
        Self {
            amount_decimal,
            credit_unit: None,
            expires_after: None,
            products: None,
            rollover: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }

    /// Sets `expires_after`.
    #[must_use]
    pub fn expires_after(mut self, expires_after: impl Into<Expiry>) -> Self {
        self.expires_after = Some(expires_after.into());
        self
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(products.into());
        self
    }

    /// Sets `rollover`.
    #[must_use]
    pub fn rollover(mut self, rollover: impl Into<Rollover>) -> Self {
        self.rollover = Some(rollover.into());
        self
    }
}

impl crate::models::codec::Decode for CreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_decimal")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("expires_after")?;
        let field_3 = fields.optional("products")?;
        let field_4 = fields.optional("rollover")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_decimal: field_0,
            credit_unit: field_1,
            expires_after: field_2,
            products: field_3,
            rollover: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_decimal", &self.amount_decimal)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "expires_after", &self.expires_after)?;
        crate::models::codec::put_some(out, "products", &self.products)?;
        crate::models::codec::put_some(out, "rollover", &self.rollover)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
