// this file is @generated
use super::{contract_value::ContractValue, quote_recurring_total::QuoteRecurringTotal};

/// What the quote adds up to, amounts in minor units of `currency`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteTotals {
    pub contract: Option<ContractValue>,

    pub currency: String,

    /// The subscription's first invoice, before tax.
    pub first_invoice: Option<i64>,

    /// The day it is issued.
    pub first_invoice_date: Option<chrono::NaiveDate>,

    /// By cadence, shortest first; one-time charges last.
    pub recurring: Vec<QuoteRecurringTotal>,

    /// Some line bills usage, which the totals leave out.
    pub usage: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteTotals {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<String>,
        recurring: Vec<QuoteRecurringTotal>,
        usage: bool,
    ) -> Self {
        Self {
            contract: None,
            currency: currency.into(),
            first_invoice: None,
            first_invoice_date: None,
            recurring,
            usage,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteTotals {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("contract")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.optional("first_invoice")?;
        let field_3 = fields.optional("first_invoice_date")?;
        let field_4 = fields.required("recurring")?;
        let field_5 = fields.required("usage")?;
        let rest = fields.rest()?;
        Ok(Self {
            contract: field_0,
            currency: field_1,
            first_invoice: field_2,
            first_invoice_date: field_3,
            recurring: field_4,
            usage: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteTotals {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "contract", &self.contract)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "first_invoice", &self.first_invoice)?;
        crate::models::codec::put_some(out, "first_invoice_date", &self.first_invoice_date)?;
        out.put("recurring", &self.recurring)?;
        out.put("usage", &self.usage)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteTotals {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteTotals {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
