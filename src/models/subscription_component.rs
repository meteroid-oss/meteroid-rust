// this file is @generated
use super::{
    price_component_id::PriceComponentId, product_id::ProductId, subscription_fee::SubscriptionFee,
    subscription_fee_billing_period_enum::SubscriptionFeeBillingPeriodEnum,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionComponent {
    pub fee: SubscriptionFee,

    pub name: String,

    pub period: SubscriptionFeeBillingPeriodEnum,

    pub price_component_id: Option<PriceComponentId>,

    pub product_id: Option<ProductId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionComponent {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        fee: impl Into<SubscriptionFee>,
        name: impl Into<String>,
        period: impl Into<SubscriptionFeeBillingPeriodEnum>,
    ) -> Self {
        Self {
            fee: fee.into(),
            name: name.into(),
            period: period.into(),
            price_component_id: None,
            product_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionComponent {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("fee")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.required("period")?;
        let field_3 = fields.optional("price_component_id")?;
        let field_4 = fields.optional("product_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            fee: field_0,
            name: field_1,
            period: field_2,
            price_component_id: field_3,
            product_id: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionComponent {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("fee", &self.fee)?;
        out.put("name", &self.name)?;
        out.put("period", &self.period)?;
        crate::models::codec::put_some(out, "price_component_id", &self.price_component_id)?;
        crate::models::codec::put_some(out, "product_id", &self.product_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionComponent {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionComponent {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
