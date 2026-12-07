// this file is @generated
use super::{last_set::LastSet, level_resource::LevelResource};

/// A limit counted by your app: the count, the last `set` and the adds since.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppCountExplain {
    pub adds_since: i64,

    pub adds_sum: rust_decimal::Decimal,

    pub count: rust_decimal::Decimal,

    pub last_add_at: Option<chrono::DateTime<chrono::Utc>>,

    pub last_set: Option<LastSet>,

    /// The resource counted; absent for the customer as a whole.
    pub resource: Option<LevelResource>,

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
    ) -> Self {
        Self {
            adds_since,
            adds_sum,
            count,
            last_add_at: None,
            last_set: None,
            resource: None,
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
        let field_4 = fields.optional("last_set")?;
        let field_5 = fields.optional("resource")?;
        let rest = fields.rest()?;
        Ok(Self {
            adds_since: field_0,
            adds_sum: field_1,
            count: field_2,
            last_add_at: field_3,
            last_set: field_4,
            resource: field_5,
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
        crate::models::codec::put_some(out, "last_set", &self.last_set)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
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
