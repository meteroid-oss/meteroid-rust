// this file is @generated

/// Every live reason, in the order the flow asks them.
#[derive(Clone, Debug, PartialEq)]
pub struct ReorderRetentionReasons {
    /// The ids of all the live reasons, each once.
    pub ids: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReorderRetentionReasons {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(ids: Vec<String>) -> Self {
        Self {
            ids,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ReorderRetentionReasons {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("ids")?;
        let rest = fields.rest()?;
        Ok(Self {
            ids: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReorderRetentionReasons {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("ids", &self.ids)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReorderRetentionReasons {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReorderRetentionReasons {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
