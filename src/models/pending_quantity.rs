// this file is @generated

/// A count to come: a decrease waiting for the period's end, an increase waiting for its payment
/// or for the next period.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PendingQuantity {
    /// When it applies; possibly past for an increase waiting for its payment.
    pub effective_at: chrono::DateTime<chrono::Utc>,

    /// The count once it applies.
    pub value: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PendingQuantity {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(effective_at: chrono::DateTime<chrono::Utc>, value: rust_decimal::Decimal) -> Self {
        Self {
            effective_at,
            value,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PendingQuantity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effective_at")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_at: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PendingQuantity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effective_at", &self.effective_at)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PendingQuantity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PendingQuantity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
