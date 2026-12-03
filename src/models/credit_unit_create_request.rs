// this file is @generated

/// A new credit unit.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditUnitCreateRequest {
    /// Immutable once created: 4 to 64 characters, A-Z/0-9/_, starting with a letter. Never an
    /// ISO currency code (those are always 3 letters).
    pub code: String,

    /// Singular display name, 1 to 64 characters, e.g. "Credit".
    pub name: String,

    /// Plural display name, 1 to 64 characters, e.g. "Credits".
    pub plural_name: String,

    /// Immutable once created: 0 to 6.
    pub precision: i32,

    /// Short display symbol, at most 8 characters.
    pub symbol: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditUnitCreateRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
        precision: i32,
    ) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            plural_name: plural_name.into(),
            precision,
            symbol: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `symbol`.
    #[must_use]
    pub fn symbol(mut self, symbol: impl Into<String>) -> Self {
        self.symbol = Some(Some(symbol.into()));
        self
    }

    /// Sends `symbol` as `null`, clearing it.
    #[must_use]
    pub fn clear_symbol(mut self) -> Self {
        self.symbol = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreditUnitCreateRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("plural_name")?;
        let field_3 = fields.required("precision")?;
        let field_4 = fields.nullable("symbol")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            name: field_1,
            plural_name: field_2,
            precision: field_3,
            symbol: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditUnitCreateRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        out.put("precision", &self.precision)?;
        crate::models::codec::put_some(out, "symbol", &self.symbol)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditUnitCreateRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditUnitCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
