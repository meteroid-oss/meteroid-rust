// this file is @generated
use super::{
    credit_unit_ref::CreditUnitRef, denomination::Denomination, metric_ref::MetricRef,
    rate_card_id::RateCardId, unmatched::Unmatched,
};

/// A rate card as lists read it, without its rates: read a card for them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RateCardSummary {
    /// Archived: it prices no new charge; the prices it rates keep rating.
    pub archived: bool,

    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The credit unit the rates are in, on a `credit_unit` card.
    pub credit_unit: Option<CreditUnitRef>,

    pub denomination: Denomination,

    /// The event properties a rate's `key` matches, in its order.
    pub dimensions: Vec<String>,

    pub id: RateCardId,

    /// The metric rated.
    pub metric: MetricRef,

    pub name: String,

    /// What usage no key matches does: `hold` keeps the invoice waiting until it is rated,
    /// `ignore` leaves it unbilled.
    pub on_unmatched: Unmatched,

    /// Rates are per this many units (1000000: per 1M tokens).
    pub unit_size: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RateCardSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        denomination: impl Into<Denomination>,
        dimensions: Vec<String>,
        id: impl Into<RateCardId>,
        metric: MetricRef,
        name: impl Into<String>,
        on_unmatched: impl Into<Unmatched>,
        unit_size: rust_decimal::Decimal,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            created_at,
            credit_unit: None,
            denomination: denomination.into(),
            dimensions,
            id: id.into(),
            metric,
            name: name.into(),
            on_unmatched: on_unmatched.into(),
            unit_size,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RateCardSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.required("denomination")?;
        let field_5 = fields.required("dimensions")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.required("metric")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.required("on_unmatched")?;
        let field_10 = fields.required("unit_size")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            created_at: field_2,
            credit_unit: field_3,
            denomination: field_4,
            dimensions: field_5,
            id: field_6,
            metric: field_7,
            name: field_8,
            on_unmatched: field_9,
            unit_size: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RateCardSummary {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("denomination", &self.denomination)?;
        out.put("dimensions", &self.dimensions)?;
        out.put("id", &self.id)?;
        out.put("metric", &self.metric)?;
        out.put("name", &self.name)?;
        out.put("on_unmatched", &self.on_unmatched)?;
        out.put("unit_size", &self.unit_size)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RateCardSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RateCardSummary {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
