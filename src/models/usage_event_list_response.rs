// this file is @generated
use super::usage_event::UsageEvent;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageEventListResponse {
    pub data: Vec<UsageEvent>,

    /// Absent on the last page.
    pub next_cursor: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageEventListResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<UsageEvent>) -> Self {
        Self {
            data,
            next_cursor: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageEventListResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let field_1 = fields.optional("next_cursor")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            next_cursor: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageEventListResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        crate::models::codec::put_some(out, "next_cursor", &self.next_cursor)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageEventListResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageEventListResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
