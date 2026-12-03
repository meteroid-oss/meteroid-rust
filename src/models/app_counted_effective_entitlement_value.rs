// this file is @generated

/// A limit counted by your app: its value and the count reported.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AppCountedEffectiveEntitlementValue {
    pub enabled: bool,

    pub limit: Option<rust_decimal::Decimal>,

    pub r#type: String,

    pub used: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AppCountedEffectiveEntitlementValue {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            limit: None,
            r#type: "APP_COUNTED".into(),
            used: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AppCountedEffectiveEntitlementValue {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("enabled")?;
        let field_1 = fields.optional("limit")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.optional("used")?;
        let rest = fields.rest()?;
        Ok(Self {
            enabled: field_0,
            limit: field_1,
            r#type: field_2,
            used: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AppCountedEffectiveEntitlementValue {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("enabled", &self.enabled)?;
        crate::models::codec::put_some(out, "limit", &self.limit)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "used", &self.used)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AppCountedEffectiveEntitlementValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AppCountedEffectiveEntitlementValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
