// this file is @generated

/// It converts as with a payment method, active with its opening invoice unpaid, as trials did
/// before `await_payment` existed: the trials running then and the plan trials moved to offers.
#[derive(Clone, Debug, PartialEq)]
pub struct ConvertWithoutPaymentMethod {
    /// `convert`: names this variant of `TrialMissingPaymentMethod`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ConvertWithoutPaymentMethod {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            r#type: "convert".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ConvertWithoutPaymentMethod {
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

impl crate::models::codec::Encode for ConvertWithoutPaymentMethod {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ConvertWithoutPaymentMethod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ConvertWithoutPaymentMethod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `convert`.
impl Default for ConvertWithoutPaymentMethod {
    fn default() -> Self {
        Self {
            r#type: "convert".into(),
            extra: serde_json::Map::new(),
        }
    }
}
