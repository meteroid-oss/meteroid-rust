// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct PerUnitPlanPricing {
    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PerUnitPlanPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rate: rust_decimal::Decimal) -> Self {
        Self {
            rate,
            r#type: "PER_UNIT".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PerUnitPlanPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("rate")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            rate: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PerUnitPlanPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PerUnitPlanPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PerUnitPlanPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
