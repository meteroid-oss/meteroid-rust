// this file is @generated
use super::rate_card::RateCard;

/// What a batch of rates did, and the card as of its day.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RatesSet {
    /// Rates added.
    pub inserted: i64,

    /// The card as of the batch's day.
    pub rate_card: RateCard,

    /// Keys removed.
    pub removed: i64,

    /// Scheduled rates the batch replaced or withdrew.
    pub replaced: i64,

    /// Rates already in force, or already there: left as they were.
    pub unchanged: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RatesSet {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        inserted: i64,
        rate_card: RateCard,
        removed: i64,
        replaced: i64,
        unchanged: i64,
    ) -> Self {
        Self {
            inserted,
            rate_card,
            removed,
            replaced,
            unchanged,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RatesSet {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("inserted")?;
        let field_1 = fields.required("rate_card")?;
        let field_2 = fields.required("removed")?;
        let field_3 = fields.required("replaced")?;
        let field_4 = fields.required("unchanged")?;
        let rest = fields.rest()?;
        Ok(Self {
            inserted: field_0,
            rate_card: field_1,
            removed: field_2,
            replaced: field_3,
            unchanged: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RatesSet {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("inserted", &self.inserted)?;
        out.put("rate_card", &self.rate_card)?;
        out.put("removed", &self.removed)?;
        out.put("replaced", &self.replaced)?;
        out.put("unchanged", &self.unchanged)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RatesSet {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RatesSet {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
