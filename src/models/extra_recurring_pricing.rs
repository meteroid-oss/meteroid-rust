// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraRecurringPricing {
    pub quantity: i32,

    pub r#type: String,

    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ExtraRecurringPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quantity: i32, unit_price: rust_decimal::Decimal) -> Self {
        Self {
            quantity,
            r#type: "EXTRA_RECURRING".into(),
            unit_price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ExtraRecurringPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("quantity")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            quantity: field_0,
            r#type: field_1,
            unit_price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExtraRecurringPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExtraRecurringPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExtraRecurringPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
