// this file is @generated
use super::{notice_waiver_input::NoticeWaiverInput, term_input::TermInput};

/// The contract term set, its cancellation policy too. Turning renewal off after the
/// opt-out deadline needs `waive_notice`, recorded with its reason on the subscription's
/// activity.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineOpSetTermVariant {
    pub term: TermInput,

    pub r#type: String,

    pub waive_notice: Option<Option<NoticeWaiverInput>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineOpSetTermVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(term: TermInput) -> Self {
        Self {
            term,
            r#type: "set_term".into(),
            waive_notice: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `waive_notice`.
    #[must_use]
    pub fn waive_notice(mut self, waive_notice: impl Into<NoticeWaiverInput>) -> Self {
        self.waive_notice = Some(Some(waive_notice.into()));
        self
    }

    /// Sends `waive_notice` as `null`, clearing it.
    #[must_use]
    pub fn clear_waive_notice(mut self) -> Self {
        self.waive_notice = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TimelineOpSetTermVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("term")?;
        let field_1 = fields.required("type")?;
        let field_2 = fields.nullable("waive_notice")?;
        let rest = fields.rest()?;
        Ok(Self {
            term: field_0,
            r#type: field_1,
            waive_notice: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineOpSetTermVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("term", &self.term)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "waive_notice", &self.waive_notice)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineOpSetTermVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineOpSetTermVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
