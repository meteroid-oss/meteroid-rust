// this file is @generated
use super::{
    customer_ref::CustomerRef, quote_id::QuoteId, quote_status::QuoteStatus,
    quote_totals::QuoteTotals, subscription_ref::SubscriptionRef,
};

/// A quote's event: what it observed beside the quote as it reads when the event is processed.
/// A quote gone by then is named by its id and customer alone.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteEventData {
    /// Values of the tenant's quote properties, by key.
    pub custom_properties: Option<std::collections::HashMap<String, serde_json::Value>>,

    pub customer: CustomerRef,

    pub hubspot_deal_id: Option<String>,

    pub number: Option<String>,

    /// The quote's id.
    pub quote: QuoteId,

    /// The decline's or the cancellation's reason, or why the conversion failed.
    pub reason: Option<String>,

    pub status: Option<QuoteStatus>,

    /// The subscription it created (`quote.converted`), or converted to.
    pub subscription: Option<SubscriptionRef>,

    pub totals: Option<QuoteTotals>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: CustomerRef, quote: impl Into<QuoteId>) -> Self {
        Self {
            custom_properties: None,
            customer,
            hubspot_deal_id: None,
            number: None,
            quote: quote.into(),
            reason: None,
            status: None,
            subscription: None,
            totals: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("custom_properties")?;
        let field_1 = fields.required("customer")?;
        let field_2 = fields.optional("hubspot_deal_id")?;
        let field_3 = fields.optional("number")?;
        let field_4 = fields.required("quote")?;
        let field_5 = fields.optional("reason")?;
        let field_6 = fields.optional("status")?;
        let field_7 = fields.optional("subscription")?;
        let field_8 = fields.optional("totals")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_properties: field_0,
            customer: field_1,
            hubspot_deal_id: field_2,
            number: field_3,
            quote: field_4,
            reason: field_5,
            status: field_6,
            subscription: field_7,
            totals: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "hubspot_deal_id", &self.hubspot_deal_id)?;
        crate::models::codec::put_some(out, "number", &self.number)?;
        out.put("quote", &self.quote)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "totals", &self.totals)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
