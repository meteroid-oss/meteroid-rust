// this file is @generated
use super::coupon_property_match::CouponPropertyMatch;

/// Who may redeem it: every condition set must hold.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouponEligibility {
    /// ISO 3166-1 alpha-2 of the customer's billing address; empty: any country.
    pub countries: Option<Vec<String>>,

    /// Custom property values the customer holds, each condition holding; empty: any.
    pub properties: Option<Vec<CouponPropertyMatch>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponEligibility {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            countries: None,
            properties: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `countries`.
    #[must_use]
    pub fn countries(mut self, countries: impl Into<Vec<String>>) -> Self {
        self.countries = Some(countries.into());
        self
    }

    /// Sets `properties`.
    #[must_use]
    pub fn properties(mut self, properties: impl Into<Vec<CouponPropertyMatch>>) -> Self {
        self.properties = Some(properties.into());
        self
    }
}

impl crate::models::codec::Decode for CouponEligibility {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("countries")?;
        let field_1 = fields.optional("properties")?;
        let rest = fields.rest()?;
        Ok(Self {
            countries: field_0,
            properties: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponEligibility {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "countries", &self.countries)?;
        crate::models::codec::put_some(out, "properties", &self.properties)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponEligibility {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponEligibility {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
