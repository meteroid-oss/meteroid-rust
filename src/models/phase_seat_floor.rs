// this file is @generated

/// The least seats of a managed quantity the phase bills, over every charge counting it.
#[derive(Clone, Debug, PartialEq)]
pub struct PhaseSeatFloor {
    /// The managed quantity, by its id or its code; responses name it by code.
    pub managed_quantity: String,

    /// The least count billed, a whole decimal string.
    pub seats: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseSeatFloor {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(managed_quantity: impl Into<String>, seats: rust_decimal::Decimal) -> Self {
        Self {
            managed_quantity: managed_quantity.into(),
            seats,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PhaseSeatFloor {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("managed_quantity")?;
        let field_1 = fields.required("seats")?;
        let rest = fields.rest()?;
        Ok(Self {
            managed_quantity: field_0,
            seats: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseSeatFloor {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("managed_quantity", &self.managed_quantity)?;
        out.put("seats", &self.seats)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseSeatFloor {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseSeatFloor {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
