// this file is @generated
use super::{customer_entitlement::CustomerEntitlement, snapshot_resource::SnapshotResource};

/// Every feature with its levels. `etag` is also the `ETag` header: sent back as
/// `If-None-Match`, it answers `304` while the values are the same (usage is not part of it).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementSnapshot {
    /// Attributes the request asserted that the stored resource holds other values of: the
    /// stored ones were used.
    pub attributes_ignored: Vec<String>,

    pub entitlements: Vec<CustomerEntitlement>,

    pub etag: String,

    pub resource: Option<SnapshotResource>,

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
        entitlements: Vec<CustomerEntitlement>,
        etag: impl Into<String>,
        warnings: Vec<String>,
    ) -> Self {
        Self {
            attributes_ignored,
            entitlements,
            etag: etag.into(),
            resource: None,
            warnings,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementSnapshot {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("attributes_ignored")?;
        let field_1 = fields.required("entitlements")?;
        let field_2 = fields.required("etag")?;
        let field_3 = fields.optional("resource")?;
        let field_4 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes_ignored: field_0,
            entitlements: field_1,
            etag: field_2,
            resource: field_3,
            warnings: field_4,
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
        out.put("entitlements", &self.entitlements)?;
        out.put("etag", &self.etag)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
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
