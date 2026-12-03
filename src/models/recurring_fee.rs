// this file is @generated
use super::{billing_type_enum::BillingTypeEnum, usage_pricing_model::UsagePricingModel};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RecurringFee {
    pub billing_type: BillingTypeEnum,

    /// Tiered, volume or package pricing of the quantity; `rate` per unit when absent.
    pub model: Option<UsagePricingModel>,

    pub quantity: i32,

    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RecurringFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        billing_type: impl Into<BillingTypeEnum>,
        quantity: i32,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            billing_type: billing_type.into(),
            model: None,
            quantity,
            rate,
            r#type: "RECURRING".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RecurringFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("billing_type")?;
        let field_1 = fields.optional("model")?;
        let field_2 = fields.required("quantity")?;
        let field_3 = fields.required("rate")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_type: field_0,
            model: field_1,
            quantity: field_2,
            rate: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RecurringFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("billing_type", &self.billing_type)?;
        crate::models::codec::put_some(out, "model", &self.model)?;
        out.put("quantity", &self.quantity)?;
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RecurringFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RecurringFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
