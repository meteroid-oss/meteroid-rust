// this file is @generated
use super::effective_entitlement::EffectiveEntitlement;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EffectiveEntitlementListResponse {
    pub data: Vec<EffectiveEntitlement>,

    /// New: `usage_unavailable` when metering could not answer for an entitlement's usage, whose
    /// `consumed` is then absent.
    pub warnings: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EffectiveEntitlementListResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(data: Vec<EffectiveEntitlement>, warnings: Vec<String>) -> Self {
        Self {
            data,
            warnings,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EffectiveEntitlementListResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("data")?;
        let field_1 = fields.required("warnings")?;
        let rest = fields.rest()?;
        Ok(Self {
            data: field_0,
            warnings: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EffectiveEntitlementListResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("data", &self.data)?;
        out.put("warnings", &self.warnings)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EffectiveEntitlementListResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EffectiveEntitlementListResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
