// this file is @generated
use super::scheduled_change::ScheduledChange;

/// The changes of a subscription waiting for their date.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Schedule {
    /// Soonest first.
    pub changes: Vec<ScheduledChange>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Schedule {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(changes: Vec<ScheduledChange>) -> Self {
        Self {
            changes,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Schedule {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("changes")?;
        let rest = fields.rest()?;
        Ok(Self {
            changes: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Schedule {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("changes", &self.changes)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Schedule {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Schedule {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
