// this file is @generated
use super::{
    me_instance::MeInstance, me_key::MeKey, me_organization::MeOrganization, me_tenant::MeTenant,
};

/// Who the calling credentials are.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Caller {
    pub instance: MeInstance,

    pub key: MeKey,

    pub organization: MeOrganization,

    pub tenant: MeTenant,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Caller {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        instance: MeInstance,
        key: MeKey,
        organization: MeOrganization,
        tenant: MeTenant,
    ) -> Self {
        Self {
            instance,
            key,
            organization,
            tenant,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Caller {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("instance")?;
        let field_1 = fields.required("key")?;
        let field_2 = fields.required("organization")?;
        let field_3 = fields.required("tenant")?;
        let rest = fields.rest()?;
        Ok(Self {
            instance: field_0,
            key: field_1,
            organization: field_2,
            tenant: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Caller {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("instance", &self.instance)?;
        out.put("key", &self.key)?;
        out.put("organization", &self.organization)?;
        out.put("tenant", &self.tenant)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Caller {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Caller {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
