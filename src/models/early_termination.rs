// this file is @generated
use super::{money::Money, term_cancellation::TermCancellation};

/// What ending the contract term early bills, on the final invoice beside the period's charges
/// (`documents`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EarlyTermination {
    /// The term's cancellation policy.
    pub cancellation: TermCancellation,

    /// The early-termination fee billed; absent when the policy bills none or it is waived.
    pub fee: Option<Money>,

    /// The first day the term lets the subscription end.
    pub free_on: chrono::NaiveDate,

    /// The milestones of the payment schedule not billed yet, billed on the ending; 0 when
    /// waived.
    pub milestones: Money,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EarlyTermination {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cancellation: impl Into<TermCancellation>,
        free_on: chrono::NaiveDate,
        milestones: Money,
    ) -> Self {
        Self {
            cancellation: cancellation.into(),
            fee: None,
            free_on,
            milestones,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EarlyTermination {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cancellation")?;
        let field_1 = fields.optional("fee")?;
        let field_2 = fields.required("free_on")?;
        let field_3 = fields.required("milestones")?;
        let rest = fields.rest()?;
        Ok(Self {
            cancellation: field_0,
            fee: field_1,
            free_on: field_2,
            milestones: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EarlyTermination {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cancellation", &self.cancellation)?;
        crate::models::codec::put_some(out, "fee", &self.fee)?;
        out.put("free_on", &self.free_on)?;
        out.put("milestones", &self.milestones)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EarlyTermination {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EarlyTermination {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
