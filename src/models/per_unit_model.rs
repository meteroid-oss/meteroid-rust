// this file is @generated

/// Every unit at one price.
#[derive(Clone, Debug, PartialEq)]
pub struct PerUnitModel {
    /// `per_unit`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Per unit, a decimal string in the currency's major unit. Negative only on metered usage
    /// priced in money: a reversal, billed as a negative line.
    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PerUnitModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit_price: rust_decimal::Decimal) -> Self {
        Self {
            r#type: "per_unit".into(),
            unit_price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PerUnitModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("type")?;
        let field_1 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            r#type: field_0,
            unit_price: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PerUnitModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PerUnitModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PerUnitModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
