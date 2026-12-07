// this file is @generated
use super::expiry::Expiry;

/// Included credit left at expiry, carried once into a new grant.
#[derive(Clone, Debug, PartialEq)]
pub struct Rollover {
    /// When the rolled-over credit expires.
    pub expires_after: Expiry,

    /// Cap per rolled grant, positive, a decimal string in the grant's currency (major unit) or
    /// credit unit; none carries all that is left.
    pub max_amount_decimal: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Rollover {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(expires_after: Expiry) -> Self {
        Self {
            expires_after,
            max_amount_decimal: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max_amount_decimal`.
    #[must_use]
    pub fn max_amount_decimal(
        mut self,
        max_amount_decimal: impl Into<rust_decimal::Decimal>,
    ) -> Self {
        self.max_amount_decimal = Some(max_amount_decimal.into());
        self
    }
}

impl crate::models::codec::Decode for Rollover {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("expires_after")?;
        let field_1 = fields.optional("max_amount_decimal")?;
        let rest = fields.rest()?;
        Ok(Self {
            expires_after: field_0,
            max_amount_decimal: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Rollover {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("expires_after", &self.expires_after)?;
        crate::models::codec::put_some(out, "max_amount_decimal", &self.max_amount_decimal)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Rollover {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Rollover {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
