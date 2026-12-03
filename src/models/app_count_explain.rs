// this file is @generated

/// A limit counted by your app, per path: the exact count, the last set, and the adds since.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppCountExplain {
    pub adds_since: i64,

    pub adds_sum: rust_decimal::Decimal,

    pub count: rust_decimal::Decimal,

    pub last_add_at: Option<chrono::DateTime<chrono::Utc>>,

    pub last_set_at: Option<chrono::DateTime<chrono::Utc>>,

    pub last_set_key: Option<String>,

    pub last_set_value: Option<rust_decimal::Decimal>,

    pub path: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppCountExplain {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        adds_since: i64,
        adds_sum: rust_decimal::Decimal,
        count: rust_decimal::Decimal,
        path: impl Into<String>,
    ) -> Self {
        Self {
            adds_since,
            adds_sum,
            count,
            last_add_at: None,
            last_set_at: None,
            last_set_key: None,
            last_set_value: None,
            path: path.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppCountExplain {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("adds_since")?;
        let field_1 = fields.required("adds_sum")?;
        let field_2 = fields.required("count")?;
        let field_3 = fields.optional("last_add_at")?;
        let field_4 = fields.optional("last_set_at")?;
        let field_5 = fields.optional("last_set_key")?;
        let field_6 = fields.optional("last_set_value")?;
        let field_7 = fields.required("path")?;
        let rest = fields.rest()?;
        Ok(Self {
            adds_since: field_0,
            adds_sum: field_1,
            count: field_2,
            last_add_at: field_3,
            last_set_at: field_4,
            last_set_key: field_5,
            last_set_value: field_6,
            path: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppCountExplain {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("adds_since", &self.adds_since)?;
        out.put("adds_sum", &self.adds_sum)?;
        out.put("count", &self.count)?;
        crate::models::codec::put_some(out, "last_add_at", &self.last_add_at)?;
        crate::models::codec::put_some(out, "last_set_at", &self.last_set_at)?;
        crate::models::codec::put_some(out, "last_set_key", &self.last_set_key)?;
        crate::models::codec::put_some(out, "last_set_value", &self.last_set_value)?;
        out.put("path", &self.path)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AppCountExplain {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AppCountExplain {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
