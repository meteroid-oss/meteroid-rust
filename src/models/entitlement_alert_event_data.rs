// this file is @generated
use super::{
    alert_period::AlertPeriod, customer_ref::CustomerRef, feature_ref::FeatureRef,
    level_kind::LevelKind, level_resource::LevelResource, subscription_ref::SubscriptionRef,
};

/// A feature's usage reached a percentage of its limit (`entitlement.usage_threshold_reached`),
/// or the limit itself (`entitlement.limit_reached`).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct EntitlementAlertEventData {
    pub as_of: chrono::DateTime<chrono::Utc>,

    pub customer: CustomerRef,

    /// Always false: usage is aggregated asynchronously.
    pub exact: bool,

    pub feature: FeatureRef,

    /// Where the threshold was crossed: across the customer, or for one of its resources (`resource`).
    /// Absent on an alert recorded before resources.
    pub level: Option<LevelKind>,

    pub limit: rust_decimal::Decimal,

    /// The metric counting the usage; absent for a limit your app counts.
    pub metric_code: Option<String>,

    pub period: AlertPeriod,

    /// With `level: resource_type`: the resource whose limit the usage crossed.
    pub resource: Option<LevelResource>,

    pub subscription: Option<SubscriptionRef>,

    /// The percent of the limit crossed, `"100"` the limit itself. Rely on it rather than on
    /// the order of arrival.
    pub threshold_percent: rust_decimal::Decimal,

    pub used: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementAlertEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        as_of: chrono::DateTime<chrono::Utc>,
        customer: CustomerRef,
        exact: bool,
        feature: FeatureRef,
        limit: rust_decimal::Decimal,
        period: AlertPeriod,
        threshold_percent: rust_decimal::Decimal,
        used: rust_decimal::Decimal,
    ) -> Self {
        Self {
            as_of,
            customer,
            exact,
            feature,
            level: None,
            limit,
            metric_code: None,
            period,
            resource: None,
            subscription: None,
            threshold_percent,
            used,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for EntitlementAlertEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("as_of")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.required("exact")?;
        let field_3 = fields.required("feature")?;
        let field_4 = fields.optional("level")?;
        let field_5 = fields.required("limit")?;
        let field_6 = fields.optional("metric_code")?;
        let field_7 = fields.required("period")?;
        let field_8 = fields.optional("resource")?;
        let field_9 = fields.optional("subscription")?;
        let field_10 = fields.required("threshold_percent")?;
        let field_11 = fields.required("used")?;
        let rest = fields.rest()?;
        Ok(Self {
            as_of: field_0,
            customer: field_1,
            exact: field_2,
            feature: field_3,
            level: field_4,
            limit: field_5,
            metric_code: field_6,
            period: field_7,
            resource: field_8,
            subscription: field_9,
            threshold_percent: field_10,
            used: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementAlertEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("as_of", &self.as_of)?;
        out.put("customer", &self.customer)?;
        out.put("exact", &self.exact)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "level", &self.level)?;
        out.put("limit", &self.limit)?;
        crate::models::codec::put_some(out, "metric_code", &self.metric_code)?;
        out.put("period", &self.period)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("threshold_percent", &self.threshold_percent)?;
        out.put("used", &self.used)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementAlertEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementAlertEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
