// this file is @generated

/// A limit's value: at most `limit`.
#[derive(Clone, Debug, PartialEq)]
pub struct LimitValue {
    /// Not negative.
    pub limit: rust_decimal::Decimal,

    /// `limit`: names this variant of `EntitlementValue`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LimitValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(limit: rust_decimal::Decimal) -> Self {
        Self {
            limit,
            r#type: "limit".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LimitValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("limit")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            limit: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LimitValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("limit", &self.limit)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LimitValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LimitValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
