// this file is @generated

/// A line written by hand: `quantity × unit_price`, taxed at `tax_rate`. On a tax-inclusive
/// invoice the price includes the tax.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvoiceLineInput {
    /// Printed under its name.
    pub description: Option<Option<String>>,

    /// The day after the last it bills; `start_date` on a new line when left out.
    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// Editing a draft, the `id` of one of its lines: the line is kept (the charge it bills, its
    /// product), what is sent replacing its value and what is left out keeping it. A line of
    /// sub-lines (tiers, packages) keeps its quantity and price. Left out: a new line, which
    /// needs `name`, `quantity` and `unit_price`.
    pub id: Option<Option<String>>,

    /// As printed.
    pub name: Option<Option<String>>,

    /// A decimal string.
    pub quantity: Option<Option<rust_decimal::Decimal>>,

    /// The days it bills, `end_date` exclusive; the invoice's date on a new line when left out.
    pub start_date: Option<Option<chrono::NaiveDate>>,

    /// A percentage, `20` for 20%, from 0 to below 100; 0 on a new line when left out.
    pub tax_rate: Option<Option<rust_decimal::Decimal>>,

    /// In the currency's major unit.
    pub unit_price: Option<Option<rust_decimal::Decimal>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceLineInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            end_date: None,
            id: None,
            name: None,
            quantity: None,
            start_date: None,
            tax_rate: None,
            unit_price: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(Some(end_date.into()));
        self
    }

    /// Sends `end_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_end_date(mut self) -> Self {
        self.end_date = Some(None);
        self
    }

    /// Sets `id`.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(Some(id.into()));
        self
    }

    /// Sends `id` as `null`, clearing it.
    #[must_use]
    pub fn clear_id(mut self) -> Self {
        self.id = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<rust_decimal::Decimal>) -> Self {
        self.quantity = Some(Some(quantity.into()));
        self
    }

    /// Sends `quantity` as `null`, clearing it.
    #[must_use]
    pub fn clear_quantity(mut self) -> Self {
        self.quantity = Some(None);
        self
    }

    /// Sets `start_date`.
    #[must_use]
    pub fn start_date(mut self, start_date: impl Into<chrono::NaiveDate>) -> Self {
        self.start_date = Some(Some(start_date.into()));
        self
    }

    /// Sends `start_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_start_date(mut self) -> Self {
        self.start_date = Some(None);
        self
    }

    /// Sets `tax_rate`.
    #[must_use]
    pub fn tax_rate(mut self, tax_rate: impl Into<rust_decimal::Decimal>) -> Self {
        self.tax_rate = Some(Some(tax_rate.into()));
        self
    }

    /// Sends `tax_rate` as `null`, clearing it.
    #[must_use]
    pub fn clear_tax_rate(mut self) -> Self {
        self.tax_rate = Some(None);
        self
    }

    /// Sets `unit_price`.
    #[must_use]
    pub fn unit_price(mut self, unit_price: impl Into<rust_decimal::Decimal>) -> Self {
        self.unit_price = Some(Some(unit_price.into()));
        self
    }

    /// Sends `unit_price` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_price(mut self) -> Self {
        self.unit_price = Some(None);
        self
    }
}

impl crate::models::codec::Decode for InvoiceLineInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("end_date")?;
        let field_2 = fields.nullable("id")?;
        let field_3 = fields.nullable("name")?;
        let field_4 = fields.nullable("quantity")?;
        let field_5 = fields.nullable("start_date")?;
        let field_6 = fields.nullable("tax_rate")?;
        let field_7 = fields.nullable("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            end_date: field_1,
            id: field_2,
            name: field_3,
            quantity: field_4,
            start_date: field_5,
            tax_rate: field_6,
            unit_price: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceLineInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "tax_rate", &self.tax_rate)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceLineInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceLineInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
