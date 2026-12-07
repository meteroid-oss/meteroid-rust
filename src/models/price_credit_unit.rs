// this file is @generated

/// A usage or overage price expressed in a credit unit: its amounts are credits, each worth
/// `rate` of the price currency when billed.
#[derive(Clone, Debug, PartialEq)]
pub struct PriceCreditUnit {
    /// What one credit is worth when billed, a decimal string in the price currency's major
    /// unit; not negative.
    pub rate: rust_decimal::Decimal,

    /// The credit unit the price's amounts are in, by code or id; responses name it by code.
    pub unit: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceCreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rate: rust_decimal::Decimal, unit: impl Into<String>) -> Self {
        Self {
            rate,
            unit: unit.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("rate")?;
        let field_1 = fields.required("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            rate: field_0,
            unit: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("rate", &self.rate)?;
        out.put("unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
