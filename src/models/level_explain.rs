// this file is @generated
use super::{
    app_count_explain::AppCountExplain, contribution::Contribution,
    credit_balance_explain::CreditBalanceExplain, deciding_candidate::DecidingCandidate,
};

/// How a level's value was made: each row's part, the subscriptions that could decide it, the
/// counts your app reported, and a limit counted from credits' balance.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct LevelExplain {
    pub app_counts: Vec<AppCountExplain>,

    pub candidates: Vec<DecidingCandidate>,

    pub contributions: Vec<Contribution>,

    pub credit_balance: Option<CreditBalanceExplain>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LevelExplain {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        app_counts: Vec<AppCountExplain>,
        candidates: Vec<DecidingCandidate>,
        contributions: Vec<Contribution>,
    ) -> Self {
        Self {
            app_counts,
            candidates,
            contributions,
            credit_balance: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LevelExplain {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("app_counts")?;
        let field_1 = fields.required("candidates")?;
        let field_2 = fields.required("contributions")?;
        let field_3 = fields.optional("credit_balance")?;
        let rest = fields.rest()?;
        Ok(Self {
            app_counts: field_0,
            candidates: field_1,
            contributions: field_2,
            credit_balance: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LevelExplain {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("app_counts", &self.app_counts)?;
        out.put("candidates", &self.candidates)?;
        out.put("contributions", &self.contributions)?;
        crate::models::codec::put_some(out, "credit_balance", &self.credit_balance)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LevelExplain {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LevelExplain {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
