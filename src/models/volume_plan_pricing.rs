// this file is @generated
use super::tier_row::TierRow;

#[derive(Clone, Debug, PartialEq)]
pub struct VolumePlanPricing {
    pub block_size: Option<i64>,

    pub tiers: Vec<TierRow>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl VolumePlanPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tiers: Vec<TierRow>) -> Self {
        Self {
            block_size: None,
            tiers,
            r#type: "VOLUME".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `block_size`.
    #[must_use]
    pub fn block_size(mut self, block_size: impl Into<i64>) -> Self {
        self.block_size = Some(block_size.into());
        self
    }
}

impl crate::models::codec::Decode for VolumePlanPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("block_size")?;
        let field_1 = fields.required("tiers")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            block_size: field_0,
            tiers: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for VolumePlanPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "block_size", &self.block_size)?;
        out.put("tiers", &self.tiers)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for VolumePlanPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for VolumePlanPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
