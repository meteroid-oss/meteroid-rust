// this file is @generated
use super::customer_id::CustomerId;

/// A wallet's balance (credit that pays any charge of any of the customer's subscriptions, net of
/// unbilled usage) reached zero; credit included with a subscription may remain.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct WalletDepletedEventData {
    /// The credit unit (its code) the amounts are in; absent for a currency.
    pub credit_unit: Option<String>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// Absent when the amounts are in a credit unit.
    pub currency: Option<String>,

    pub customer_id: CustomerId,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl WalletDepletedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer_id: impl Into<CustomerId>) -> Self {
        Self {
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            customer_id: customer_id.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for WalletDepletedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("credit_unit")?;
        let field_1 = fields.optional("credit_unit_precision")?;
        let field_2 = fields.optional("currency")?;
        let field_3 = fields.required("customer_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_unit: field_0,
            credit_unit_precision: field_1,
            currency: field_2,
            customer_id: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for WalletDepletedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for WalletDepletedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for WalletDepletedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
