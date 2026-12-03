// this file is @generated
use super::{
    billing_period_enum::BillingPeriodEnum, billing_type::BillingType,
    plan_usage_pricing_model::PlanUsagePricingModel,
};

/// Extra recurring fee
#[derive(Clone, Debug, PartialEq)]
pub struct ExtraRecurringPlanFee {
    pub billing_type: BillingType,

    pub cadence: BillingPeriodEnum,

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

impl ExtraRecurringPlanFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        billing_type: impl Into<BillingType>,
        cadence: impl Into<BillingPeriodEnum>,
        quantity: i32,
        unit_price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            billing_type: billing_type.into(),
            cadence: cadence.into(),
            model: None,
            quantity,
            r#type: "EXTRA_RECURRING".into(),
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

impl crate::models::codec::Decode for ExtraRecurringPlanFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("billing_type")?;
        let field_1 = fields.required("cadence")?;
        let field_2 = fields.optional("model")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_type: field_0,
            cadence: field_1,
            model: field_2,
            quantity: field_3,
            r#type: field_4,
            unit_price: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExtraRecurringPlanFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("billing_type", &self.billing_type)?;
        out.put("cadence", &self.cadence)?;
        crate::models::codec::put_some(out, "model", &self.model)?;
        out.put("quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExtraRecurringPlanFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExtraRecurringPlanFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
