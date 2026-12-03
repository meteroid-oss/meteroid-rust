// this file is @generated
use super::usage_cost::UsageCost;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UsageCostRow {
    pub bucket_start: chrono::DateTime<chrono::Utc>,

    /// Rounded to the currency's minor unit so that the rows of a billing period add up to the
    /// invoiced amount. Absent when the metric's aggregation cannot be priced per bucket.
    pub cost: Option<UsageCost>,

    /// False when the price depends on the whole period's usage (tiered, volume, package,
    /// capacity): the cost is then what the bucket adds to the period's price so far. A period's
    /// rows still add up to its invoiced amount.
    pub exact: bool,

    /// The value of `group_by` for the row. Absent when the request is not grouped, or the usage
    /// has no value for the property.
    pub group: Option<String>,

    pub quantity: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UsageCostRow {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        bucket_start: chrono::DateTime<chrono::Utc>,
        exact: bool,
        quantity: rust_decimal::Decimal,
    ) -> Self {
        Self {
            bucket_start,
            cost: None,
            exact,
            group: None,
            quantity,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UsageCostRow {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("bucket_start")?;
        let field_1 = fields.optional("cost")?;
        let field_2 = fields.required("exact")?;
        let field_3 = fields.optional("group")?;
        let field_4 = fields.required("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            bucket_start: field_0,
            cost: field_1,
            exact: field_2,
            group: field_3,
            quantity: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UsageCostRow {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("bucket_start", &self.bucket_start)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        out.put("exact", &self.exact)?;
        crate::models::codec::put_some(out, "group", &self.group)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UsageCostRow {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UsageCostRow {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
