// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct TierRow {
    pub first_unit: i64,

    pub flat_cap: Option<rust_decimal::Decimal>,

    pub flat_fee: Option<rust_decimal::Decimal>,

    pub rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TierRow {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(first_unit: i64, rate: rust_decimal::Decimal) -> Self {
        Self {
            first_unit,
            flat_cap: None,
            flat_fee: None,
            rate,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `flat_cap`.
    #[must_use]
    pub fn flat_cap(mut self, flat_cap: impl Into<rust_decimal::Decimal>) -> Self {
        self.flat_cap = Some(flat_cap.into());
        self
    }

    /// Sets `flat_fee`.
    #[must_use]
    pub fn flat_fee(mut self, flat_fee: impl Into<rust_decimal::Decimal>) -> Self {
        self.flat_fee = Some(flat_fee.into());
        self
    }
}

impl crate::models::codec::Decode for TierRow {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("first_unit")?;
        let field_1 = fields.optional("flat_cap")?;
        let field_2 = fields.optional("flat_fee")?;
        let field_3 = fields.required("rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            first_unit: field_0,
            flat_cap: field_1,
            flat_fee: field_2,
            rate: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TierRow {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("first_unit", &self.first_unit)?;
        crate::models::codec::put_some(out, "flat_cap", &self.flat_cap)?;
        crate::models::codec::put_some(out, "flat_fee", &self.flat_fee)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TierRow {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TierRow {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
