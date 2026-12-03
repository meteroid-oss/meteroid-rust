// this file is @generated
use super::{component_parameters::ComponentParameters, price_component_id::PriceComponentId};

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentParameterization {
    pub component_id: PriceComponentId,

    pub parameters: ComponentParameters,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ComponentParameterization {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(component_id: impl Into<PriceComponentId>, parameters: ComponentParameters) -> Self {
        Self {
            component_id: component_id.into(),
            parameters,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ComponentParameterization {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("component_id")?;
        let field_1 = fields.required("parameters")?;
        let rest = fields.rest()?;
        Ok(Self {
            component_id: field_0,
            parameters: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ComponentParameterization {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("component_id", &self.component_id)?;
        out.put("parameters", &self.parameters)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ComponentParameterization {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ComponentParameterization {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
