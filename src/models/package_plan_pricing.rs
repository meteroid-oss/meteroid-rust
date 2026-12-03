// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct PackagePlanPricing {
    pub block_size: i64,

    pub rate: rust_decimal::Decimal,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PackagePlanPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(block_size: i64, rate: rust_decimal::Decimal) -> Self {
        Self {
            block_size,
            rate,
            r#type: "PACKAGE".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PackagePlanPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("block_size")?;
        let field_1 = fields.required("rate")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            block_size: field_0,
            rate: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PackagePlanPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("block_size", &self.block_size)?;
        out.put("rate", &self.rate)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PackagePlanPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PackagePlanPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
