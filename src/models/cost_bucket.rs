// this file is @generated
use super::usage_amount::UsageAmount;

/// A bucket of usage and what it costs, priced as its invoice line prices it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CostBucket {
    /// Rounded to the minor unit, so a period's buckets add up to what it invoices. Absent when
    /// the aggregation cannot be priced per bucket.
    pub cost: Option<UsageAmount>,

    /// False when the price depends on the whole period's usage (tiers, volume, packages,
    /// levels): the cost is then what the bucket adds to the period's price so far.
    pub exact: bool,

    /// The value of `group_by`; absent when not grouped, or for usage without the property.
    pub group: Option<String>,

    /// The bucket's usage, aggregated as the metric aggregates.
    pub quantity: rust_decimal::Decimal,

    /// When the bucket starts; it lasts the read's `granularity`.
    pub start: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CostBucket {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        exact: bool,
        quantity: rust_decimal::Decimal,
        start: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            cost: None,
            exact,
            group: None,
            quantity,
            start,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CostBucket {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cost")?;
        let field_1 = fields.required("exact")?;
        let field_2 = fields.optional("group")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.required("start")?;
        let rest = fields.rest()?;
        Ok(Self {
            cost: field_0,
            exact: field_1,
            group: field_2,
            quantity: field_3,
            start: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CostBucket {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        out.put("exact", &self.exact)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        out.put("quantity", &self.quantity)?;
        out.put("start", &self.start)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CostBucket {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CostBucket {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
