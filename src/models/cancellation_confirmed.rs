// this file is @generated

/// The subscription set to cancel.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CancellationConfirmed {
    /// The last day of service.
    pub effective_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellationConfirmed {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(effective_date: chrono::NaiveDate) -> Self {
        Self {
            effective_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellationConfirmed {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effective_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_date: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellationConfirmed {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effective_date", &self.effective_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellationConfirmed {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellationConfirmed {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
