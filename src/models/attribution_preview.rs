// this file is @generated

/// Where the last 7 days of the metric's usage would go, summed over up to 20 customers with
/// subscriptions for a resource (`sampled` when there are more): what each side's subscriptions
/// bill, each reading the metric's aggregation over its own events.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AttributionPreview {
    /// The three quantities add up to the usage (a sum or count metric) and split it in shares.
    /// False for latest, max, min, mean and distinct count: each is what its subscriptions bill,
    /// and they don't add up to the usage.
    pub additive: bool,

    /// Billed by the customer's own subscriptions.
    pub customer_subscriptions: rust_decimal::Decimal,

    /// The draft invoices the change recomputes.
    pub draft_invoices: i32,

    pub from: chrono::DateTime<chrono::Utc>,

    /// Billed by no subscription.
    pub not_billed: rust_decimal::Decimal,

    /// Billed by subscriptions for a resource.
    pub resource_subscriptions: rust_decimal::Decimal,

    pub sampled: bool,

    pub sampled_customers: i32,

    pub until: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AttributionPreview {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        additive: bool,
        customer_subscriptions: rust_decimal::Decimal,
        draft_invoices: i32,
        from: chrono::DateTime<chrono::Utc>,
        not_billed: rust_decimal::Decimal,
        resource_subscriptions: rust_decimal::Decimal,
        sampled: bool,
        sampled_customers: i32,
        until: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            additive,
            customer_subscriptions,
            draft_invoices,
            from,
            not_billed,
            resource_subscriptions,
            sampled,
            sampled_customers,
            until,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AttributionPreview {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("additive")?;
        let field_1 = fields.required("customer_subscriptions")?;
        let field_2 = fields.required("draft_invoices")?;
        let field_3 = fields.required("from")?;
        let field_4 = fields.required("not_billed")?;
        let field_5 = fields.required("resource_subscriptions")?;
        let field_6 = fields.required("sampled")?;
        let field_7 = fields.required("sampled_customers")?;
        let field_8 = fields.required("until")?;
        let rest = fields.rest()?;
        Ok(Self {
            additive: field_0,
            customer_subscriptions: field_1,
            draft_invoices: field_2,
            from: field_3,
            not_billed: field_4,
            resource_subscriptions: field_5,
            sampled: field_6,
            sampled_customers: field_7,
            until: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AttributionPreview {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("additive", &self.additive)?;
        out.put("customer_subscriptions", &self.customer_subscriptions)?;
        out.put("draft_invoices", &self.draft_invoices)?;
        out.put("from", &self.from)?;
        out.put("not_billed", &self.not_billed)?;
        out.put("resource_subscriptions", &self.resource_subscriptions)?;
        out.put("sampled", &self.sampled)?;
        out.put("sampled_customers", &self.sampled_customers)?;
        out.put("until", &self.until)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AttributionPreview {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AttributionPreview {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
