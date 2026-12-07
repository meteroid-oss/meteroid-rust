// this file is @generated
use super::expiry_unit::ExpiryUnit;

/// When granted credit expires: so many days or months after it is granted, or at the end of
/// the period invoiced.
#[derive(Clone, Debug, PartialEq)]
pub struct Expiry {
    /// Days, months, or the billing period.
    pub unit: ExpiryUnit,

    /// How many days or months; required with them, refused with `billing_period`.
    pub value: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Expiry {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit: impl Into<ExpiryUnit>) -> Self {
        Self {
            unit: unit.into(),
            value: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<i32>) -> Self {
        self.value = Some(value.into());
        self
    }
}

impl crate::models::codec::Decode for Expiry {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("unit")?;
        let field_1 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            unit: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Expiry {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("unit", &self.unit)?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Expiry {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Expiry {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
