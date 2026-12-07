// this file is @generated
use super::termination_fee::TerminationFee;

/// Cancelled before the term's end with an early-termination fee, the period paid in advance
/// kept.
#[derive(Clone, Debug, PartialEq)]
pub struct CancellableWithFee {
    pub fee: TerminationFee,

    /// `with_fee`: names this variant of `TermCancellation`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellableWithFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(fee: impl Into<TerminationFee>) -> Self {
        Self {
            fee: fee.into(),
            r#type: "with_fee".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellableWithFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("fee")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            fee: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellableWithFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("fee", &self.fee)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellableWithFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellableWithFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
