// this file is @generated
use super::{
    subscription_price_component_id::SubscriptionPriceComponentId, timeline_item_id::TimelineItemId,
};

/// A percentage off one charge for a window.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct DatedDiscount {
    pub charge: SubscriptionPriceComponentId,

    /// Exclusive.
    pub end_date: chrono::NaiveDate,

    pub id: TimelineItemId,

    pub label: Option<String>,

    pub name: Option<String>,

    /// Above 0, at most 100: `"20"` is 20%.
    pub percent: rust_decimal::Decimal,

    pub prorated: bool,

    pub reason: Option<String>,

    pub start_date: chrono::NaiveDate,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DatedDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        charge: impl Into<SubscriptionPriceComponentId>,
        end_date: chrono::NaiveDate,
        id: impl Into<TimelineItemId>,
        percent: rust_decimal::Decimal,
        prorated: bool,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            charge: charge.into(),
            end_date,
            id: id.into(),
            label: None,
            name: None,
            percent,
            prorated,
            reason: None,
            start_date,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for DatedDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("charge")?;
        let field_1 = fields.required("end_date")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.optional("label")?;
        let field_4 = fields.optional("name")?;
        let field_5 = fields.required("percent")?;
        let field_6 = fields.required("prorated")?;
        let field_7 = fields.optional("reason")?;
        let field_8 = fields.required("start_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            charge: field_0,
            end_date: field_1,
            id: field_2,
            label: field_3,
            name: field_4,
            percent: field_5,
            prorated: field_6,
            reason: field_7,
            start_date: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DatedDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("charge", &self.charge)?;
        out.put("end_date", &self.end_date)?;
        out.put("id", &self.id)?;
        out.put("label", &self.label)?;
        out.put("name", &self.name)?;
        out.put("percent", &self.percent)?;
        out.put("prorated", &self.prorated)?;
        out.put("reason", &self.reason)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DatedDiscount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DatedDiscount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
