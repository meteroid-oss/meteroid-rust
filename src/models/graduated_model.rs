// this file is @generated
use super::tier::Tier;

/// Each unit priced by the tier it falls in.
#[derive(Clone, Debug, PartialEq)]
pub struct GraduatedModel {
    /// 1 to 100 tiers, the first starting at unit 0, ascending.
    pub tiers: Vec<Tier>,

    /// `graduated`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GraduatedModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(tiers: Vec<Tier>) -> Self {
        Self {
            tiers,
            r#type: "graduated".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for GraduatedModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("tiers")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            tiers: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GraduatedModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("tiers", &self.tiers)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GraduatedModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GraduatedModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
