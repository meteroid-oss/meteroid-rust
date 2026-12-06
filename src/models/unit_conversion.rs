// this file is @generated
use super::rounding::Rounding;

/// Usage divided by `factor` (tokens priced per 1M: 1000000), then each period's total rounded.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitConversion {
    /// What usage is divided by, 1 or more.
    pub factor: i32,

    /// How each period's divided total is rounded.
    pub rounding: Rounding,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UnitConversion {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(factor: i32, rounding: impl Into<Rounding>) -> Self {
        Self {
            factor,
            rounding: rounding.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UnitConversion {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("factor")?;
        let field_1 = fields.required("rounding")?;
        let rest = fields.rest()?;
        Ok(Self {
            factor: field_0,
            rounding: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UnitConversion {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("factor", &self.factor)?;
        out.put("rounding", &self.rounding)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UnitConversion {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UnitConversion {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
