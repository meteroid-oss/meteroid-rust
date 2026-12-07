// this file is @generated
use super::{on_decrease::OnDecrease, on_increase::OnIncrease};

/// A merge patch; the code never changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateManagedQuantity {
    /// 1 to 255 characters.
    pub name: Option<Option<String>>,

    /// Applies to the changes made from then on.
    pub on_decrease: Option<Option<OnDecrease>>,

    /// Applies to the changes made from then on.
    pub on_increase: Option<Option<OnIncrease>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateManagedQuantity {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            name: None,
            on_decrease: None,
            on_increase: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `on_decrease`.
    #[must_use]
    pub fn on_decrease(mut self, on_decrease: impl Into<OnDecrease>) -> Self {
        self.on_decrease = Some(Some(on_decrease.into()));
        self
    }

    /// Sends `on_decrease` as `null`, clearing it.
    #[must_use]
    pub fn clear_on_decrease(mut self) -> Self {
        self.on_decrease = Some(None);
        self
    }

    /// Sets `on_increase`.
    #[must_use]
    pub fn on_increase(mut self, on_increase: impl Into<OnIncrease>) -> Self {
        self.on_increase = Some(Some(on_increase.into()));
        self
    }

    /// Sends `on_increase` as `null`, clearing it.
    #[must_use]
    pub fn clear_on_increase(mut self) -> Self {
        self.on_increase = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateManagedQuantity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("name")?;
        let field_1 = fields.nullable("on_decrease")?;
        let field_2 = fields.nullable("on_increase")?;
        let rest = fields.rest()?;
        Ok(Self {
            name: field_0,
            on_decrease: field_1,
            on_increase: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateManagedQuantity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "on_decrease", &self.on_decrease)?;
        crate::models::codec::put_some(out, "on_increase", &self.on_increase)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateManagedQuantity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateManagedQuantity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
