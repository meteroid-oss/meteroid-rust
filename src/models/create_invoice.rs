// this file is @generated
use super::{invoice_line_input::InvoiceLineInput, new_invoice_status::NewInvoiceStatus};

/// A one-off invoice, written by hand: billed beside any subscription.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateInvoice {
    /// ISO 4217; the customer's when left out.
    pub currency: Option<Option<String>>,

    /// Validated against the tenant's invoice custom property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The customer's id or external id.
    pub customer: String,

    /// Its net terms from the day it is issued when left out.
    pub due_date: Option<Option<chrono::NaiveDate>>,

    /// Today when left out.
    pub invoice_date: Option<Option<chrono::NaiveDate>>,

    /// One at least, each with its `name`, `quantity` and `unit_price` (no `id`).
    pub lines: Vec<InvoiceLineInput>,

    /// A note printed on the invoice.
    pub memo: Option<Option<String>>,

    /// The customer's purchase order number, printed on the invoice.
    pub purchase_order: Option<Option<String>>,

    /// `draft` by default.
    pub status: Option<NewInvoiceStatus>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateInvoice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer: impl Into<String>, lines: Vec<InvoiceLineInput>) -> Self {
        Self {
            currency: None,
            custom_properties: None,
            customer: customer.into(),
            due_date: None,
            invoice_date: None,
            lines,
            memo: None,
            purchase_order: None,
            status: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
        self
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
        self
    }

    /// Sets `due_date`.
    #[must_use]
    pub fn due_date(mut self, due_date: impl Into<chrono::NaiveDate>) -> Self {
        self.due_date = Some(Some(due_date.into()));
        self
    }

    /// Sends `due_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_due_date(mut self) -> Self {
        self.due_date = Some(None);
        self
    }

    /// Sets `invoice_date`.
    #[must_use]
    pub fn invoice_date(mut self, invoice_date: impl Into<chrono::NaiveDate>) -> Self {
        self.invoice_date = Some(Some(invoice_date.into()));
        self
    }

    /// Sends `invoice_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoice_date(mut self) -> Self {
        self.invoice_date = Some(None);
        self
    }

    /// Sets `memo`.
    #[must_use]
    pub fn memo(mut self, memo: impl Into<String>) -> Self {
        self.memo = Some(Some(memo.into()));
        self
    }

    /// Sends `memo` as `null`, clearing it.
    #[must_use]
    pub fn clear_memo(mut self) -> Self {
        self.memo = Some(None);
        self
    }

    /// Sets `purchase_order`.
    #[must_use]
    pub fn purchase_order(mut self, purchase_order: impl Into<String>) -> Self {
        self.purchase_order = Some(Some(purchase_order.into()));
        self
    }

    /// Sends `purchase_order` as `null`, clearing it.
    #[must_use]
    pub fn clear_purchase_order(mut self) -> Self {
        self.purchase_order = Some(None);
        self
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, status: impl Into<NewInvoiceStatus>) -> Self {
        self.status = Some(status.into());
        self
    }
}

impl crate::models::codec::Decode for CreateInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("currency")?;
        let field_1 = fields.nullable("custom_properties")?;
        let field_2 = fields.required("customer")?;
        let field_3 = fields.nullable("due_date")?;
        let field_4 = fields.nullable("invoice_date")?;
        let field_5 = fields.required("lines")?;
        let field_6 = fields.nullable("memo")?;
        let field_7 = fields.nullable("purchase_order")?;
        let field_8 = fields.optional("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            currency: field_0,
            custom_properties: field_1,
            customer: field_2,
            due_date: field_3,
            invoice_date: field_4,
            lines: field_5,
            memo: field_6,
            purchase_order: field_7,
            status: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("customer", &self.customer)?;
        crate::models::codec::put_some(out, "due_date", &self.due_date)?;
        crate::models::codec::put_some(out, "invoice_date", &self.invoice_date)?;
        out.put("lines", &self.lines)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
