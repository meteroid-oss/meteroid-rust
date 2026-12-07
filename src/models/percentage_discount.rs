// this file is @generated

/// A percentage off each invoice it discounts.
#[derive(Clone, Debug, PartialEq)]
pub struct PercentageDiscount {
    /// Above 0, at most 100: `"20"` is 20%.
    pub percent: rust_decimal::Decimal,

    /// `percentage`: names this variant of `CouponDiscount`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PercentageDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(percent: rust_decimal::Decimal) -> Self {
        Self {
            percent,
            r#type: "percentage".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PercentageDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("percent")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            percent: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PercentageDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("percent", &self.percent)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PercentageDiscount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PercentageDiscount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
