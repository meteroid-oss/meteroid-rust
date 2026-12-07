// this file is @generated

/// A share of the amount the metric sums (payment volume), in major units of the price currency.
/// A free tier is a credit the plan grants.
#[derive(Clone, Debug, PartialEq)]
pub struct PercentageModel {
    /// 2.9 for 2.9%, from 0 to 100.
    pub percent: rust_decimal::Decimal,

    /// `percentage`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PercentageModel {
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

impl crate::models::codec::Decode for PercentageModel {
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

impl crate::models::codec::Encode for PercentageModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("percent", &self.percent)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PercentageModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PercentageModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
