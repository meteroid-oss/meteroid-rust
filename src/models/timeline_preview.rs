// this file is @generated
use super::projection_out::ProjectionOut;

/// What the edit bills, nothing written.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TimelinePreview {
    pub projection: ProjectionOut,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelinePreview {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(projection: ProjectionOut) -> Self {
        Self {
            projection,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TimelinePreview {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("projection")?;
        let rest = fields.rest()?;
        Ok(Self {
            projection: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelinePreview {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("projection", &self.projection)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelinePreview {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelinePreview {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
