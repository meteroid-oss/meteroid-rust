// this file is @generated

/// Component names — matched against `ReplacePlanRequest::components[].name`.
#[derive(Clone, Debug, PartialEq)]
pub struct ComponentsScope {
    pub component_names: Vec<String>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ComponentsScope {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(component_names: Vec<String>) -> Self {
        Self {
            component_names,
            r#type: "components".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ComponentsScope {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("component_names")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            component_names: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ComponentsScope {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("component_names", &self.component_names)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ComponentsScope {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ComponentsScope {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
