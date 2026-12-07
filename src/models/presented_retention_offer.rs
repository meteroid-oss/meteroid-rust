// this file is @generated
use super::{next_invoice_change::NextInvoiceChange, retention_offer_kind::RetentionOfferKind};

/// What the customer is offered to stay.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PresentedRetentionOffer {
    pub description: String,

    /// A coupon offer's discount, e.g. "20% off your next 3 invoices".
    pub discount_label: Option<String>,

    /// When the discount or the plan change would apply.
    pub effective_date: Option<chrono::NaiveDate>,

    pub kind: RetentionOfferKind,

    pub next_invoice: Option<NextInvoiceChange>,

    /// A plan change offer's target plan.
    pub plan_name: Option<String>,

    /// What else the customer should know, e.g. when the regular price applies again.
    pub terms: Option<String>,

    pub title: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PresentedRetentionOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        description: impl Into<String>,
        kind: impl Into<RetentionOfferKind>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            description: description.into(),
            discount_label: None,
            effective_date: None,
            kind: kind.into(),
            next_invoice: None,
            plan_name: None,
            terms: None,
            title: title.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PresentedRetentionOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("description")?;
        let field_1 = fields.optional("discount_label")?;
        let field_2 = fields.optional("effective_date")?;
        let field_3 = fields.required("kind")?;
        let field_4 = fields.optional("next_invoice")?;
        let field_5 = fields.optional("plan_name")?;
        let field_6 = fields.optional("terms")?;
        let field_7 = fields.required("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            discount_label: field_1,
            effective_date: field_2,
            kind: field_3,
            next_invoice: field_4,
            plan_name: field_5,
            terms: field_6,
            title: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PresentedRetentionOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("description", &self.description)?;
        crate::models::codec::put_some(out, "discount_label", &self.discount_label)?;
        crate::models::codec::put_some(out, "effective_date", &self.effective_date)?;
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "next_invoice", &self.next_invoice)?;
        crate::models::codec::put_some(out, "plan_name", &self.plan_name)?;
        crate::models::codec::put_some(out, "terms", &self.terms)?;
        out.put("title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PresentedRetentionOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PresentedRetentionOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
