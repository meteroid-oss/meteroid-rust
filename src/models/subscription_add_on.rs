// this file is @generated
use super::{
    add_on_id::AddOnId, subscription_add_on_id::SubscriptionAddOnId,
    subscription_fee::SubscriptionFee,
    subscription_fee_billing_period_enum::SubscriptionFeeBillingPeriodEnum,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionAddOn {
    pub add_on_id: Option<AddOnId>,

    pub fee: SubscriptionFee,

    pub id: Option<SubscriptionAddOnId>,

    pub name: String,

    pub period: SubscriptionFeeBillingPeriodEnum,

    pub quantity: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        fee: impl Into<SubscriptionFee>,
        name: impl Into<String>,
        period: impl Into<SubscriptionFeeBillingPeriodEnum>,
        quantity: i32,
    ) -> Self {
        Self {
            add_on_id: None,
            fee: fee.into(),
            id: None,
            name: name.into(),
            period: period.into(),
            quantity,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_on_id")?;
        let field_1 = fields.required("fee")?;
        let field_2 = fields.optional("id")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("period")?;
        let field_5 = fields.required("quantity")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on_id: field_0,
            fee: field_1,
            id: field_2,
            name: field_3,
            period: field_4,
            quantity: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_on_id", &self.add_on_id)?;
        out.put("fee", &self.fee)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("period", &self.period)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
