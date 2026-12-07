// this file is @generated

/// A product to create; it grants nothing until its features are made (`POST /features`). It
/// takes no `entitlements`: they name its features, so they are set once those exist, with
/// `PATCH /products/{id_or_code}`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateProduct {
    /// Unique per tenant, immutable; the name's slug when left out.
    pub code: Option<Option<String>>,

    /// A color token (`slate`, `blue`, `green`, `amber`, `red`, `violet`, `pink`, `teal`).
    pub color: Option<Option<String>>,

    /// 4,096 characters at most.
    pub description: Option<Option<String>>,

    /// The product family, by code or id, live; the default family when left out.
    pub family: Option<Option<String>>,

    /// A lucide icon name the dashboard ships (`box`, `cpu`, `users`…).
    pub icon: Option<Option<String>>,

    /// 1 to 255 characters.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateProduct {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            code: None,
            color: None,
            description: None,
            family: None,
            icon: None,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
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

    /// Sets `family`.
    #[must_use]
    pub fn family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(Some(family.into()));
        self
    }

    /// Sends `family` as `null`, clearing it.
    #[must_use]
    pub fn clear_family(mut self) -> Self {
        self.family = Some(None);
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
}

impl crate::models::codec::Decode for CreateProduct {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("code")?;
        let field_1 = fields.nullable("color")?;
        let field_2 = fields.nullable("description")?;
        let field_3 = fields.nullable("family")?;
        let field_4 = fields.nullable("icon")?;
        let field_5 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            color: field_1,
            description: field_2,
            family: field_3,
            icon: field_4,
            name: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateProduct {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "color", &self.color)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "family", &self.family)?;
        crate::models::codec::put_some(out, "icon", &self.icon)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
