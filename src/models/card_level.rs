// this file is @generated

/// A usage level a visitor may pick on a card.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CardLevel {
    /// The usage included each period, in the metric's unit, a whole decimal string.
    pub included: rust_decimal::Decimal,

    /// `price` per month, for a card billed on a longer period.
    pub monthly_equivalent: Option<rust_decimal::Decimal>,

    /// Per unit used above `included`; none when priced in a credit unit or left off the card.
    pub overage_rate: Option<rust_decimal::Decimal>,

    /// The card's price with this level, a decimal string in the page's currency.
    pub price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CardLevel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(included: rust_decimal::Decimal, price: rust_decimal::Decimal) -> Self {
        Self {
            included,
            monthly_equivalent: None,
            overage_rate: None,
            price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CardLevel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("included")?;
        let field_1 = fields.optional("monthly_equivalent")?;
        let field_2 = fields.optional("overage_rate")?;
        let field_3 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            monthly_equivalent: field_1,
            overage_rate: field_2,
            price: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CardLevel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("included", &self.included)?;
        crate::models::codec::put_some(out, "monthly_equivalent", &self.monthly_equivalent)?;
        crate::models::codec::put_some(out, "overage_rate", &self.overage_rate)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CardLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CardLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
