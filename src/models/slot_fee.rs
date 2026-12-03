// this file is @generated
use super::usage_pricing_model::UsagePricingModel;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SlotFee {
    pub initial_slots: i32,

    pub max_slots: Option<i32>,

    pub min_slots: Option<i32>,

    /// Tiered, volume or package pricing of the seat count; per seat at `unit_rate` when absent.
    pub model: Option<UsagePricingModel>,

    pub r#type: String,

    pub unit: String,

    /// The price of each seat, or of the first tier or package when `model` prices the count.
    pub unit_rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SlotFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        initial_slots: i32,
        unit: impl Into<String>,
        unit_rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            initial_slots,
            max_slots: None,
            min_slots: None,
            model: None,
            r#type: "SLOT".into(),
            unit: unit.into(),
            unit_rate,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SlotFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("initial_slots")?;
        let field_1 = fields.optional("max_slots")?;
        let field_2 = fields.optional("min_slots")?;
        let field_3 = fields.optional("model")?;
        let field_4 = fields.required("type")?;
        let field_5 = fields.required("unit")?;
        let field_6 = fields.required("unit_rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            initial_slots: field_0,
            max_slots: field_1,
            min_slots: field_2,
            model: field_3,
            r#type: field_4,
            unit: field_5,
            unit_rate: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SlotFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("initial_slots", &self.initial_slots)?;
        crate::models::codec::put_some(out, "max_slots", &self.max_slots)?;
        crate::models::codec::put_some(out, "min_slots", &self.min_slots)?;
        crate::models::codec::put_some(out, "model", &self.model)?;
        out.put("type", &self.r#type)?;
        out.put("unit", &self.unit)?;
        out.put("unit_rate", &self.unit_rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SlotFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SlotFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
