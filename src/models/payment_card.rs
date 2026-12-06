// this file is @generated

/// A card's details, as its provider tells them.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct PaymentCard {
    pub brand: Option<String>,

    /// 1 to 12.
    pub exp_month: Option<i32>,

    pub exp_year: Option<i32>,

    /// Its last four digits.
    pub last4: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaymentCard {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            brand: None,
            exp_month: None,
            exp_year: None,
            last4: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaymentCard {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("brand")?;
        let field_1 = fields.optional("exp_month")?;
        let field_2 = fields.optional("exp_year")?;
        let field_3 = fields.optional("last4")?;
        let rest = fields.rest()?;
        Ok(Self {
            brand: field_0,
            exp_month: field_1,
            exp_year: field_2,
            last4: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaymentCard {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "brand", &self.brand)?;
        crate::models::codec::put_some(out, "exp_month", &self.exp_month)?;
        crate::models::codec::put_some(out, "exp_year", &self.exp_year)?;
        crate::models::codec::put_some(out, "last4", &self.last4)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaymentCard {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaymentCard {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
