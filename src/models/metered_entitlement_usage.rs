// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct MeteredEntitlementUsage {
    pub consumed: Option<rust_decimal::Decimal>,

    /// Switched on, but refused: the `BLOCK` limit (plus its grace) is reached, so `enabled` is
    /// false until the window resets. Never set for a limit grouped by a property.
    pub limit_reached: Option<bool>,

    pub remaining: Option<rust_decimal::Decimal>,

    pub reset_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MeteredEntitlementUsage {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            consumed: None,
            limit_reached: None,
            remaining: None,
            reset_at: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MeteredEntitlementUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("consumed")?;
        let field_1 = fields.optional("limit_reached")?;
        let field_2 = fields.optional("remaining")?;
        let field_3 = fields.optional("reset_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            consumed: field_0,
            limit_reached: field_1,
            remaining: field_2,
            reset_at: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MeteredEntitlementUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "consumed", &self.consumed)?;
        crate::models::codec::put_some(out, "limit_reached", &self.limit_reached)?;
        crate::models::codec::put_some(out, "remaining", &self.remaining)?;
        crate::models::codec::put_some(out, "reset_at", &self.reset_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MeteredEntitlementUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MeteredEntitlementUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
