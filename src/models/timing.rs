// this file is @generated
use super::{billing::Billing, recurrence::Recurrence};

/// When a charge bills. Left out of a request, a metered charge bills recurring in arrears
/// (in advance when priced in levels), any other recurring in advance.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    /// At the start of the period, or at its end. A one-time charge, seats and usage levels
    /// bill in advance; other usage in arrears.
    pub billing: Billing,

    /// Each period, or once.
    pub recurrence: Recurrence,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Timing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(billing: impl Into<Billing>, recurrence: impl Into<Recurrence>) -> Self {
        Self {
            billing: billing.into(),
            recurrence: recurrence.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Timing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("billing")?;
        let field_1 = fields.required("recurrence")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing: field_0,
            recurrence: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Timing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("billing", &self.billing)?;
        out.put("recurrence", &self.recurrence)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Timing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Timing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
