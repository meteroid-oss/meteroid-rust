// this file is @generated
use super::snapshot_entitlement::SnapshotEntitlement;

/// Every feature with its levels. `etag` is also the `ETag` header: send it back as
/// `If-None-Match` to get a 304 while nothing changed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementSnapshot {
    /// Asserted attributes the stored resource's own overrode.
    pub attributes_ignored: Vec<String>,

    pub data: Vec<SnapshotEntitlement>,

    pub etag: String,

    /// `usage_unavailable`: a level's usage could not be read, its `used` is absent.
    pub warnings: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementSnapshot {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        attributes_ignored: Vec<String>,
        data: Vec<SnapshotEntitlement>,
        etag: impl Into<String>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            attributes_ignored,
            data,
            etag: etag.into(),
            warnings,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementSnapshot {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attributes_ignored")?;
        let field_1 = fields.required("data")?;
        let field_2 = fields.required("etag")?;
        let field_3 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes_ignored: field_0,
            data: field_1,
            etag: field_2,
            warnings: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementSnapshot {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("attributes_ignored", &self.attributes_ignored)?;
        out.put("data", &self.data)?;
        out.put("etag", &self.etag)?;
        out.put("warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementSnapshot {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementSnapshot {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
