// this file is @generated
use super::entitlement_input::EntitlementInput;

/// A merge patch: a field left out is unchanged, `null` clears it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateProduct {
    /// A color token (`slate`, `blue`, `green`, `amber`, `red`, `violet`, `pink`, `teal`).
    pub color: Option<Option<String>>,

    /// 4,096 characters at most.
    pub description: Option<Option<String>>,

    /// The default rows of its features, replaced together: each names one of its features, and
    /// one of its features left out loses its defaults. Features are made with their product
    /// (`POST /features`).
    pub entitlements: Option<Option<Vec<EntitlementInput>>>,

    /// A lucide icon name the dashboard ships (`box`, `cpu`, `users`…).
    pub icon: Option<Option<String>>,

    /// 1 to 255 characters; it cannot be cleared.
    pub name: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateProduct {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            color: None,
            description: None,
            entitlements: None,
            icon: None,
            name: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `color`.
    #[must_use]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(Some(color.into()));
        self
    }

    /// Sends `color` as `null`, clearing it.
    #[must_use]
    pub fn clear_color(mut self) -> Self {
        self.color = Some(None);
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `entitlements`.
    #[must_use]
    pub fn entitlements(mut self, entitlements: impl Into<Vec<EntitlementInput>>) -> Self {
        self.entitlements = Some(Some(entitlements.into()));
        self
    }

    /// Sends `entitlements` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlements(mut self) -> Self {
        self.entitlements = Some(None);
        self
    }

    /// Sets `icon`.
    #[must_use]
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(Some(icon.into()));
        self
    }

    /// Sends `icon` as `null`, clearing it.
    #[must_use]
    pub fn clear_icon(mut self) -> Self {
        self.icon = Some(None);
        self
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
}

impl crate::models::codec::Decode for UpdateProduct {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("color")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("entitlements")?;
        let field_3 = fields.nullable("icon")?;
        let field_4 = fields.nullable("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            color: field_0,
            description: field_1,
            entitlements: field_2,
            icon: field_3,
            name: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateProduct {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "color", &self.color)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "icon", &self.icon)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
