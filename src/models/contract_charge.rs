// this file is @generated
use super::{contract_charge_type::ContractChargeType, money::Money};

/// An amount the subscription's contract bills once, on `date`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ContractCharge {
    pub amount: Money,

    /// The day it is billed: an early-termination fee on the subscription's last day.
    pub date: chrono::NaiveDate,

    /// Its name on the invoice.
    pub name: String,

    pub r#type: ContractChargeType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ContractCharge {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: Money,
        date: chrono::NaiveDate,
        name: impl Into<String>,
        r#type: impl Into<ContractChargeType>,
    ) -> Self {
        Self {
            amount,
            date,
            name: name.into(),
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ContractCharge {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("date")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            date: field_1,
            name: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ContractCharge {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("date", &self.date)?;
        out.put("name", &self.name)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ContractCharge {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ContractCharge {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
