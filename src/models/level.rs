// this file is @generated

/// A level of a price sold in levels: a fee each period including some usage, with an overage
/// rate beyond it.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    /// The usage the level includes each period, a whole decimal string.
    pub included: rust_decimal::Decimal,

    /// Per unit used beyond `included`, billed in arrears; a decimal string in the currency's
    /// major unit.
    pub overage_unit_price: rust_decimal::Decimal,

    /// The level's fee each period, billed in advance; a decimal string in the currency's major
    /// unit.
    pub price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Level {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        included: rust_decimal::Decimal,
        overage_unit_price: rust_decimal::Decimal,
        price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            included,
            overage_unit_price,
            price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Level {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("included")?;
        let field_1 = fields.required("overage_unit_price")?;
        let field_2 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            overage_unit_price: field_1,
            price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Level {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("included", &self.included)?;
        out.put("overage_unit_price", &self.overage_unit_price)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Level {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Level {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
