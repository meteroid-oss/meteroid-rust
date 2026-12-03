// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct CapacityPricing {
    pub included: i64,

    pub overage_rate: rust_decimal::Decimal,

    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CapacityPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        included: i64,
        overage_rate: rust_decimal::Decimal,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            included,
            overage_rate,
            rate,
            r#type: "CAPACITY".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CapacityPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("included")?;
        let field_1 = fields.required("overage_rate")?;
        let field_2 = fields.required("rate")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            overage_rate: field_1,
            rate: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CapacityPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("included", &self.included)?;
        out.put("overage_rate", &self.overage_rate)?;
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CapacityPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CapacityPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
