// this file is @generated
use super::country_code::CountryCode;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    pub city: Option<String>,

    pub country: Option<CountryCode>,

    pub line1: Option<String>,

    pub line2: Option<String>,

    pub state: Option<String>,

    pub zip_code: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Address {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            city: None,
            country: None,
            line1: None,
            line2: None,
            state: None,
            zip_code: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `city`.
    #[must_use]
    pub fn city(mut self, city: impl Into<String>) -> Self {
        self.city = Some(city.into());
        self
    }

    /// Sets `country`.
    #[must_use]
    pub fn country(mut self, country: impl Into<CountryCode>) -> Self {
        self.country = Some(country.into());
        self
    }

    /// Sets `line1`.
    #[must_use]
    pub fn line1(mut self, line1: impl Into<String>) -> Self {
        self.line1 = Some(line1.into());
        self
    }

    /// Sets `line2`.
    #[must_use]
    pub fn line2(mut self, line2: impl Into<String>) -> Self {
        self.line2 = Some(line2.into());
        self
    }

    /// Sets `state`.
    #[must_use]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
        self
    }

    /// Sets `zip_code`.
    #[must_use]
    pub fn zip_code(mut self, zip_code: impl Into<String>) -> Self {
        self.zip_code = Some(zip_code.into());
        self
    }
}

impl crate::models::codec::Decode for Address {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("city")?;
        let field_1 = fields.optional("country")?;
        let field_2 = fields.optional("line1")?;
        let field_3 = fields.optional("line2")?;
        let field_4 = fields.optional("state")?;
        let field_5 = fields.optional("zip_code")?;
        let rest = fields.rest()?;
        Ok(Self {
            city: field_0,
            country: field_1,
            line1: field_2,
            line2: field_3,
            state: field_4,
            zip_code: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Address {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "city", &self.city)?;
        crate::models::codec::put_some(out, "country", &self.country)?;
        crate::models::codec::put_some(out, "line1", &self.line1)?;
        crate::models::codec::put_some(out, "line2", &self.line2)?;
        crate::models::codec::put_some(out, "state", &self.state)?;
        crate::models::codec::put_some(out, "zip_code", &self.zip_code)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Address {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Address {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
