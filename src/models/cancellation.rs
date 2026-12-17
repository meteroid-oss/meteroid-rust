// this file is @generated

/// A cancellation waiting for its date: revoke it with `POST …/cancel/revoke` (or `DELETE
/// …/scheduled-changes/{id}`, the same).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Cancellation {
    /// The day the subscription ends.
    pub effective_date: chrono::NaiveDate,

    /// Asked by the customer, from the portal, rather than by the tenant.
    pub initiated_by_customer: bool,

    /// The reason sent with it.
    pub reason: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Cancellation {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(effective_date: chrono::NaiveDate, initiated_by_customer: bool) -> Self {
        Self {
            effective_date,
            initiated_by_customer,
            reason: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Cancellation {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("effective_date")?;
        let field_1 = fields.required("initiated_by_customer")?;
        let field_2 = fields.optional("reason")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_date: field_0,
            initiated_by_customer: field_1,
            reason: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Cancellation {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("effective_date", &self.effective_date)?;
        out.put("initiated_by_customer", &self.initiated_by_customer)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Cancellation {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Cancellation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
