// this file is @generated
use super::{tenant_environment::TenantEnvironment, tenant_id::TenantId};

/// The tenant every call with these credentials reads and writes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeTenant {
    /// Its reporting currency (ISO 4217).
    pub currency: String,

    pub environment: TenantEnvironment,

    pub id: TenantId,

    /// Whether it is live: a `production` environment, whose invoices and payments are real.
    /// Every other environment is a test one.
    pub livemode: bool,

    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeTenant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        environment: impl Into<TenantEnvironment>,
        id: impl Into<TenantId>,
        livemode: bool,
        name: impl Into<String>,
    ) -> Self {
        Self {
            currency: currency.into(),
            environment: environment.into(),
            id: id.into(),
            livemode,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeTenant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("currency")?;
        let field_1 = fields.required("environment")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("livemode")?;
        let field_4 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            environment: field_1,
            id: field_2,
            livemode: field_3,
            name: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeTenant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("currency", &self.currency)?;
        out.put("environment", &self.environment)?;
        out.put("id", &self.id)?;
        out.put("livemode", &self.livemode)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeTenant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeTenant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
