// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct CapacityThreshold {
    pub included_amount: i64,

    pub per_unit_overage: rust_decimal::Decimal,

    pub price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CapacityThreshold {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        included_amount: i64,
        per_unit_overage: rust_decimal::Decimal,
        price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            included_amount,
            per_unit_overage,
            price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CapacityThreshold {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("included_amount")?;
        let field_1 = fields.required("per_unit_overage")?;
        let field_2 = fields.required("price")?;
        let rest = fields.rest()?;
        Ok(Self {
            included_amount: field_0,
            per_unit_overage: field_1,
            price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CapacityThreshold {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("included_amount", &self.included_amount)?;
        out.put("per_unit_overage", &self.per_unit_overage)?;
        out.put("price", &self.price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CapacityThreshold {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CapacityThreshold {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
