// this file is @generated

/// The period an alert was measured over; `end` absent for one that never ends.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AlertPeriod {
    pub end: Option<chrono::DateTime<chrono::Utc>>,

    pub start: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AlertPeriod {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(start: chrono::DateTime<chrono::Utc>) -> Self {
        Self {
            end: None,
            start,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AlertPeriod {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("end")?;
        let field_1 = fields.required("start")?;
        let rest = fields.rest()?;
        Ok(Self {
            end: field_0,
            start: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AlertPeriod {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "end", &self.end)?;
        out.put("start", &self.start)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AlertPeriod {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AlertPeriod {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
