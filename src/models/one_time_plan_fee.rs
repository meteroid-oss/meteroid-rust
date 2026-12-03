// this file is @generated
use super::plan_usage_pricing_model::PlanUsagePricingModel;

/// One-time fee
#[derive(Clone, Debug, PartialEq)]
pub struct OneTimePlanFee {
    /// Per unit, tiered, volume or package pricing of `quantity`; `unit_price` × `quantity` when
    /// absent. When set, `unit_price` is ignored on input.
    pub model: Option<PlanUsagePricingModel>,

    pub quantity: i32,

    pub r#type: String,

    /// The price of each unit, or of the first tier or package when `model` prices the quantity.
    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OneTimePlanFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quantity: i32, unit_price: rust_decimal::Decimal) -> Self {
        Self {
            model: None,
            quantity,
            r#type: "ONE_TIME".into(),
            unit_price,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `model`.
    #[must_use]
    pub fn model(mut self, model: impl Into<PlanUsagePricingModel>) -> Self {
        self.model = Some(model.into());
        self
    }
}

impl crate::models::codec::Decode for OneTimePlanFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("model")?;
        let field_1 = fields.required("quantity")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            model: field_0,
            quantity: field_1,
            r#type: field_2,
            unit_price: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OneTimePlanFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "model", &self.model)?;
        out.put("quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OneTimePlanFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OneTimePlanFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
