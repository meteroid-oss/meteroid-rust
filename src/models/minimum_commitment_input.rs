// this file is @generated
use super::minimum_commitment_input_scope::MinimumCommitmentInputScope;

#[derive(Clone, Debug, PartialEq)]
pub struct MinimumCommitmentInput {
    /// Decimal string in the plan currency.
    pub amount: String,

    pub scope: MinimumCommitmentInputScope,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MinimumCommitmentInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: impl Into<String>, scope: impl Into<MinimumCommitmentInputScope>) -> Self {
        Self {
            amount: amount.into(),
            scope: scope.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MinimumCommitmentInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("scope")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            scope: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MinimumCommitmentInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("scope", &self.scope)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MinimumCommitmentInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MinimumCommitmentInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
