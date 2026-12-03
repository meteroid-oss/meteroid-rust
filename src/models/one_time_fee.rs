// this file is @generated
use super::usage_pricing_model::UsagePricingModel;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OneTimeFee {
    /// Tiered, volume or package pricing of the quantity; `rate` per unit when absent.
    pub model: Option<UsagePricingModel>,

    pub quantity: i32,

    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OneTimeFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quantity: i32, rate: rust_decimal::Decimal) -> Self {
        Self {
            model: None,
            quantity,
            rate,
            r#type: "ONE_TIME".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OneTimeFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("model")?;
        let field_1 = fields.required("quantity")?;
        let field_2 = fields.required("rate")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            model: field_0,
            quantity: field_1,
            rate: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OneTimeFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "model", &self.model)?;
        out.put("quantity", &self.quantity)?;
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OneTimeFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OneTimeFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
