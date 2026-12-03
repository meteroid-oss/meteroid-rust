// this file is @generated
use super::{billing_period_enum::BillingPeriodEnum, pricing::Pricing};

#[derive(Clone, Debug, PartialEq)]
pub struct PriceInput {
    pub cadence: BillingPeriodEnum,

    pub currency: String,

    pub pricing: Pricing,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cadence: impl Into<BillingPeriodEnum>,
        currency: impl Into<String>,
        pricing: impl Into<Pricing>,
    ) -> Self {
        Self {
            cadence: cadence.into(),
            currency: currency.into(),
            pricing: pricing.into(),
            r#type: "NEW".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cadence")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("pricing")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            currency: field_1,
            pricing: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cadence", &self.cadence)?;
        out.put("currency", &self.currency)?;
        out.put("pricing", &self.pricing)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
