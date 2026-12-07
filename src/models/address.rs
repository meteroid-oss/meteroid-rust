// this file is @generated
use super::country_code::CountryCode;

/// A postal address; every part may be left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    /// The city or locality.
    pub city: Option<String>,

    /// ISO 3166-1 alpha-2.
    pub country: Option<CountryCode>,

    /// The street and number.
    pub line1: Option<String>,

    /// The rest of the street address: a building, a suite, a floor.
    pub line2: Option<String>,

    /// The postal or ZIP code.
    pub postal_code: Option<String>,

    /// State, province or region.
    pub state: Option<String>,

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
            postal_code: None,
            state: None,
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

    /// Sets `postal_code`.
    #[must_use]
    pub fn postal_code(mut self, postal_code: impl Into<String>) -> Self {
        self.postal_code = Some(postal_code.into());
        self
    }

    /// Sets `state`.
    #[must_use]
    pub fn state(mut self, state: impl Into<String>) -> Self {
        self.state = Some(state.into());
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
        let field_4 = fields.optional("postal_code")?;
        let field_5 = fields.optional("state")?;
        let rest = fields.rest()?;
        Ok(Self {
            city: field_0,
            country: field_1,
            line1: field_2,
            line2: field_3,
            postal_code: field_4,
            state: field_5,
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
        crate::models::codec::put_some(out, "postal_code", &self.postal_code)?;
        crate::models::codec::put_some(out, "state", &self.state)?;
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
