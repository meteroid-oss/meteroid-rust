// this file is @generated

/// An operator ending a contract term before the day it lets the subscription end.
#[derive(Clone, Debug, PartialEq)]
pub struct EndTermEarly {
    /// Why the term ends early, 1 to 500 characters.
    pub reason: String,

    /// Give back the unused time billed in advance for the period it ends in, which an early
    /// ending keeps otherwise.
    pub refund_unused: Option<bool>,

    /// Bill neither the early-termination fee nor the milestones of the payment schedule not
    /// billed yet.
    pub waive_charges: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EndTermEarly {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
            refund_unused: None,
            waive_charges: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `refund_unused`.
    #[must_use]
    pub fn refund_unused(mut self, refund_unused: impl Into<bool>) -> Self {
        self.refund_unused = Some(refund_unused.into());
        self
    }

    /// Sets `waive_charges`.
    #[must_use]
    pub fn waive_charges(mut self, waive_charges: impl Into<bool>) -> Self {
        self.waive_charges = Some(waive_charges.into());
        self
    }
}

impl crate::models::codec::Decode for EndTermEarly {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("reason")?;
        let field_1 = fields.optional("refund_unused")?;
        let field_2 = fields.optional("waive_charges")?;
        let rest = fields.rest()?;
        Ok(Self {
            reason: field_0,
            refund_unused: field_1,
            waive_charges: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EndTermEarly {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("reason", &self.reason)?;
        crate::models::codec::put_some(out, "refund_unused", &self.refund_unused)?;
        crate::models::codec::put_some(out, "waive_charges", &self.waive_charges)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EndTermEarly {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EndTermEarly {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
