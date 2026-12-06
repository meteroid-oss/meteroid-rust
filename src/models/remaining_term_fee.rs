// this file is @generated

/// An early-termination fee of a share of the fixed fees left to the term's end.
#[derive(Clone, Debug, PartialEq)]
pub struct RemainingTermFee {
    /// 0 to 100.
    pub percent: rust_decimal::Decimal,

    /// `percent_of_remaining`: names this variant of `TerminationFee`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RemainingTermFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(percent: rust_decimal::Decimal) -> Self {
        Self {
            percent,
            r#type: "percent_of_remaining".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RemainingTermFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("percent")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            percent: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RemainingTermFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("percent", &self.percent)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RemainingTermFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RemainingTermFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
