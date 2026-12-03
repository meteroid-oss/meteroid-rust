// this file is @generated
use super::usage_pricing_model::UsagePricingModel;

#[derive(Clone, Debug, PartialEq)]
pub struct UsagePricing {
    pub model: UsagePricingModel,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsagePricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(model: impl Into<UsagePricingModel>) -> Self {
        Self {
            model: model.into(),
            r#type: "USAGE".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsagePricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("model")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            model: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsagePricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("model", &self.model)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsagePricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsagePricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
