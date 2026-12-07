// this file is @generated
use super::{feature_ref::FeatureRef, level_resource::LevelResource};

/// The count after a report.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppCount {
    /// False for a report older than the last `set`: recorded, and changing nothing.
    pub applied: bool,

    pub count: rust_decimal::Decimal,

    pub feature: FeatureRef,

    /// The store had the key: its first answer, nothing applied again.
    pub replayed: bool,

    /// The resource counted; absent for the customer as a whole.
    pub resource: Option<LevelResource>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppCount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applied: bool,
        count: rust_decimal::Decimal,
        feature: FeatureRef,
        replayed: bool,
    ) -> Self {
        Self {
            applied,
            count,
            feature,
            replayed,
            resource: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppCount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied")?;
        let field_1 = fields.required("count")?;
        let field_2 = fields.required("feature")?;
        let field_3 = fields.required("replayed")?;
        let field_4 = fields.optional("resource")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied: field_0,
            count: field_1,
            feature: field_2,
            replayed: field_3,
            resource: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppCount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied", &self.applied)?;
        out.put("count", &self.count)?;
        out.put("feature", &self.feature)?;
        out.put("replayed", &self.replayed)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AppCount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AppCount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
