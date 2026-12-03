// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct LinkedSegmentationMatrix {
    pub dimension1_key: String,

    pub dimension2_key: String,

    pub r#type: String,

    pub values: std::collections::HashMap<String, Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LinkedSegmentationMatrix {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        dimension1_key: impl Into<String>,
        dimension2_key: impl Into<String>,
        values: std::collections::HashMap<String, Vec<String>>,
    ) -> Self {
        Self {
            dimension1_key: dimension1_key.into(),
            dimension2_key: dimension2_key.into(),
            r#type: "LINKED".into(),
            values,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LinkedSegmentationMatrix {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("dimension1_key")?;
        let field_1 = fields.required("dimension2_key")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("values")?;
        let rest = fields.rest()?;
        Ok(Self {
            dimension1_key: field_0,
            dimension2_key: field_1,
            r#type: field_2,
            values: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LinkedSegmentationMatrix {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("dimension1_key", &self.dimension1_key)?;
        out.put("dimension2_key", &self.dimension2_key)?;
        out.put("type", &self.r#type)?;
        out.put("values", &self.values)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LinkedSegmentationMatrix {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LinkedSegmentationMatrix {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
