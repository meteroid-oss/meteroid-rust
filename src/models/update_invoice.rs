// this file is @generated
use super::invoice_line_input::InvoiceLineInput;

/// A JSON merge patch of an invoice: its custom properties at any status; its lines, memo,
/// purchase order and due date while it is a draft.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateInvoice {
    /// A draft's or an unpaid issued invoice's. `false`: no automatic charge is made, neither its
    /// first nor a retry; set back to `true`, its next attempt is planned as the dunning policy
    /// would have.
    pub auto_collection: Option<Option<bool>>,

    /// Merged into the invoice's: a key sent `null` is removed. Validated against the tenant's
    /// invoice custom property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// A draft's; `null`: its net terms from the day it is issued.
    pub due_date: Option<Option<chrono::NaiveDate>>,

    /// A draft's lines, all of them (a list replaces): a line kept is named by its `id`, a line
    /// left out is removed, a line without an `id` is added. The draft then finalizes from these
    /// lines as written, no longer priced again from the usage.
    pub lines: Option<Option<Vec<InvoiceLineInput>>>,

    /// A draft's; `null` clears it.
    pub memo: Option<Option<String>>,

    /// A draft's; `null` clears it.
    pub purchase_order: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateInvoice {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            auto_collection: None,
            custom_properties: None,
            due_date: None,
            lines: None,
            memo: None,
            purchase_order: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `auto_collection`.
    #[must_use]
    pub fn auto_collection(mut self, auto_collection: impl Into<bool>) -> Self {
        self.auto_collection = Some(Some(auto_collection.into()));
        self
    }

    /// Sends `auto_collection` as `null`, clearing it.
    #[must_use]
    pub fn clear_auto_collection(mut self) -> Self {
        self.auto_collection = Some(None);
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

    /// Sets `lines`.
    #[must_use]
    pub fn lines(mut self, lines: impl Into<Vec<InvoiceLineInput>>) -> Self {
        self.lines = Some(Some(lines.into()));
        self
    }

    /// Sends `lines` as `null`, clearing it.
    #[must_use]
    pub fn clear_lines(mut self) -> Self {
        self.lines = Some(None);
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
}

impl crate::models::codec::Decode for UpdateInvoice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("auto_collection")?;
        let field_1 = fields.nullable("custom_properties")?;
        let field_2 = fields.nullable("due_date")?;
        let field_3 = fields.nullable("lines")?;
        let field_4 = fields.nullable("memo")?;
        let field_5 = fields.nullable("purchase_order")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_collection: field_0,
            custom_properties: field_1,
            due_date: field_2,
            lines: field_3,
            memo: field_4,
            purchase_order: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateInvoice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_collection", &self.auto_collection)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "due_date", &self.due_date)?;
        crate::models::codec::put_some(out, "lines", &self.lines)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateInvoice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateInvoice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
