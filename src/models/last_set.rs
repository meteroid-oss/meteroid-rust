// this file is @generated

/// The last `set` of a count.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LastSet {
    pub at: chrono::DateTime<chrono::Utc>,

    pub count: rust_decimal::Decimal,

    pub key: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LastSet {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(at: chrono::DateTime<chrono::Utc>, count: rust_decimal::Decimal) -> Self {
        Self {
            at,
            count,
            key: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LastSet {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("at")?;
        let field_1 = fields.required("count")?;
        let field_2 = fields.optional("key")?;
        let rest = fields.rest()?;
        Ok(Self {
            at: field_0,
            count: field_1,
            key: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LastSet {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("at", &self.at)?;
        out.put("count", &self.count)?;
        crate::models::codec::put_some(out, "key", &self.key)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LastSet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LastSet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
