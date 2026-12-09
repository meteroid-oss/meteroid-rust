// this file is @generated
use super::{tenant_environment::TenantEnvironment, tenant_id::TenantId};

/// The tenant: its environment and the currencies it bills in.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Tenant {
    /// The currencies its customers, plans and invoices may be in (ISO 4217).
    pub available_currencies: Vec<String>,

    /// Its reporting currency (ISO 4217).
    pub currency: String,

    pub environment: TenantEnvironment,

    pub id: TenantId,

    /// Whether it is live: a `production` environment, whose invoices and payments are real.
    pub livemode: bool,

    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Tenant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        available_currencies: Vec<String>,
        currency: impl Into<String>,
        environment: impl Into<TenantEnvironment>,
        id: impl Into<TenantId>,
        livemode: bool,
        name: impl Into<String>,
    ) -> Self {
        Self {
            available_currencies,
            currency: currency.into(),
            environment: environment.into(),
            id: id.into(),
            livemode,
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Tenant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("available_currencies")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("environment")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("livemode")?;
        let field_5 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            available_currencies: field_0,
            currency: field_1,
            environment: field_2,
            id: field_3,
            livemode: field_4,
            name: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Tenant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("available_currencies", &self.available_currencies)?;
        out.put("currency", &self.currency)?;
        out.put("environment", &self.environment)?;
        out.put("id", &self.id)?;
        out.put("livemode", &self.livemode)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Tenant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Tenant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
