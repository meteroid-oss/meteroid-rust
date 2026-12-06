// this file is @generated

/// Collected outside Meteroid: its invoices offer no way to pay.
#[derive(Clone, Debug, PartialEq)]
pub struct ExternalPayment {
    /// `external`: names this variant of `PaymentMethods`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ExternalPayment {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            r#type: "external".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ExternalPayment {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            r#type: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExternalPayment {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExternalPayment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExternalPayment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `external`.
impl Default for ExternalPayment {
    fn default() -> Self {
        Self {
            r#type: "external".into(),
            extra: serde_json::Map::new(),
        }
    }
}
