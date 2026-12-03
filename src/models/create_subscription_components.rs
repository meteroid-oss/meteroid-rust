// this file is @generated
use super::{
    component_override::ComponentOverride, component_parameterization::ComponentParameterization,
    extra_component::ExtraComponent, price_component_id::PriceComponentId,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateSubscriptionComponents {
    pub extra_components: Option<Option<Vec<ExtraComponent>>>,

    pub overridden_components: Option<Option<Vec<ComponentOverride>>>,

    pub parameterized_components: Option<Option<Vec<ComponentParameterization>>>,

    pub remove_components: Option<Option<Vec<PriceComponentId>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateSubscriptionComponents {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            extra_components: None,
            overridden_components: None,
            parameterized_components: None,
            remove_components: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `extra_components`.
    #[must_use]
    pub fn extra_components(mut self, extra_components: impl Into<Vec<ExtraComponent>>) -> Self {
        self.extra_components = Some(Some(extra_components.into()));
        self
    }

    /// Sends `extra_components` as `null`, clearing it.
    #[must_use]
    pub fn clear_extra_components(mut self) -> Self {
        self.extra_components = Some(None);
        self
    }

    /// Sets `overridden_components`.
    #[must_use]
    pub fn overridden_components(
        mut self,
        overridden_components: impl Into<Vec<ComponentOverride>>,
    ) -> Self {
        self.overridden_components = Some(Some(overridden_components.into()));
        self
    }

    /// Sends `overridden_components` as `null`, clearing it.
    #[must_use]
    pub fn clear_overridden_components(mut self) -> Self {
        self.overridden_components = Some(None);
        self
    }

    /// Sets `parameterized_components`.
    #[must_use]
    pub fn parameterized_components(
        mut self,
        parameterized_components: impl Into<Vec<ComponentParameterization>>,
    ) -> Self {
        self.parameterized_components = Some(Some(parameterized_components.into()));
        self
    }

    /// Sends `parameterized_components` as `null`, clearing it.
    #[must_use]
    pub fn clear_parameterized_components(mut self) -> Self {
        self.parameterized_components = Some(None);
        self
    }

    /// Sets `remove_components`.
    #[must_use]
    pub fn remove_components(
        mut self,
        remove_components: impl Into<Vec<PriceComponentId>>,
    ) -> Self {
        self.remove_components = Some(Some(remove_components.into()));
        self
    }

    /// Sends `remove_components` as `null`, clearing it.
    #[must_use]
    pub fn clear_remove_components(mut self) -> Self {
        self.remove_components = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateSubscriptionComponents {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("extra_components")?;
        let field_1 = fields.nullable("overridden_components")?;
        let field_2 = fields.nullable("parameterized_components")?;
        let field_3 = fields.nullable("remove_components")?;
        let rest = fields.rest()?;
        Ok(Self {
            extra_components: field_0,
            overridden_components: field_1,
            parameterized_components: field_2,
            remove_components: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateSubscriptionComponents {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "extra_components", &self.extra_components)?;
        crate::models::codec::put_some(out, "overridden_components", &self.overridden_components)?;
        crate::models::codec::put_some(
            out,
            "parameterized_components",
            &self.parameterized_components,
        )?;
        crate::models::codec::put_some(out, "remove_components", &self.remove_components)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateSubscriptionComponents {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateSubscriptionComponents {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
