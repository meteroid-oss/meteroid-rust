// this file is @generated
use super::metric_dimension::MetricDimension;

#[derive(Clone, Debug, PartialEq)]
pub struct DoubleSegmentationMatrix {
    pub dimension1: MetricDimension,

    pub dimension2: MetricDimension,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DoubleSegmentationMatrix {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(dimension1: MetricDimension, dimension2: MetricDimension) -> Self {
        Self {
            dimension1,
            dimension2,
            r#type: "DOUBLE".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DoubleSegmentationMatrix {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("dimension1")?;
        let field_1 = fields.required("dimension2")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            dimension1: field_0,
            dimension2: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DoubleSegmentationMatrix {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("dimension1", &self.dimension1)?;
        out.put("dimension2", &self.dimension2)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DoubleSegmentationMatrix {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DoubleSegmentationMatrix {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
