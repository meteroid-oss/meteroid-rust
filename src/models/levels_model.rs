// this file is @generated
use super::level::Level;

/// Levels a buyer picks between, fewest units first.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelsModel {
    /// 1 to 100 levels, `included` strictly ascending.
    pub levels: Vec<Level>,

    /// `levels`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LevelsModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(levels: Vec<Level>) -> Self {
        Self {
            levels,
            r#type: "levels".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LevelsModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("levels")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            levels: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LevelsModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("levels", &self.levels)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LevelsModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LevelsModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
