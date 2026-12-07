// this file is @generated
use super::license_condition::LicenseCondition;

/// The instance's license as the process that answered holds it: a license stored by another
/// process reaches every process within seconds, so a test harness polls it here.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct MeLicense {
    pub condition: LicenseCondition,

    /// The codes of the features it enables.
    pub entitlements: Vec<String>,

    /// Signed for one activation of a reusable code, for a few hours, never renewed.
    pub ephemeral: bool,

    pub expires_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Signed before entitlements: it grants every feature, listed or not.
    pub grants_all: bool,

    /// The license's id, while licensed.
    pub id: Option<String>,

    /// For dev and staging use only: no Production tenant.
    pub non_production: bool,

    /// A non-production license grants nothing while a Production tenant exists.
    pub suspended_by_production_tenant: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeLicense {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        condition: impl Into<LicenseCondition>,
        entitlements: Vec<String>,
        ephemeral: bool,
        grants_all: bool,
        non_production: bool,
        suspended_by_production_tenant: bool,
    ) -> Self {
        Self {
            condition: condition.into(),
            entitlements,
            ephemeral,
            expires_at: None,
            grants_all,
            id: None,
            non_production,
            suspended_by_production_tenant,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeLicense {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("condition")?;
        let field_1 = fields.required("entitlements")?;
        let field_2 = fields.required("ephemeral")?;
        let field_3 = fields.optional("expires_at")?;
        let field_4 = fields.required("grants_all")?;
        let field_5 = fields.optional("id")?;
        let field_6 = fields.required("non_production")?;
        let field_7 = fields.required("suspended_by_production_tenant")?;
        let rest = fields.rest()?;
        Ok(Self {
            condition: field_0,
            entitlements: field_1,
            ephemeral: field_2,
            expires_at: field_3,
            grants_all: field_4,
            id: field_5,
            non_production: field_6,
            suspended_by_production_tenant: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeLicense {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("condition", &self.condition)?;
        out.put("entitlements", &self.entitlements)?;
        out.put("ephemeral", &self.ephemeral)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        out.put("grants_all", &self.grants_all)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        out.put("non_production", &self.non_production)?;
        out.put(
            "suspended_by_production_tenant",
            &self.suspended_by_production_tenant,
        )?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeLicense {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeLicense {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
