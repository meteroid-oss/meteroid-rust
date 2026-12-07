// this file is @generated
use super::credited_sub_line::CreditedSubLine;

/// An invoice line credited, by exactly one of `quantity`, `amount` and `sub_lines`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditedLine {
    /// An amount credited before tax, in minor units, at most what is left of the line: for a
    /// line no unit price expresses (a minimum's shortfall, usage priced in credits).
    pub amount: Option<Option<i64>>,

    /// The invoice line, by its `id` (`lines[].id` of the invoice).
    pub line: String,

    /// Units credited at the line's unit price; a line priced by tiers, a volume or a package
    /// credits what its model priced less what it prices the units kept. The note's line keeps
    /// the invoice line's `quantity` and reads the rate that amounts to: 2 of 3 units at 11.99
    /// read `quantity` 3 at `unit_price` 7.99333…, 23.98 in all.
    pub quantity: Option<Option<rust_decimal::Decimal>>,

    /// Sub-lines credited; the line's other sub-lines are not.
    pub sub_lines: Option<Vec<CreditedSubLine>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditedLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(line: impl Into<String>) -> Self {
        Self {
            amount: None,
            line: line.into(),
            quantity: None,
            sub_lines: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `amount`.
    #[must_use]
    pub fn amount(mut self, amount: impl Into<i64>) -> Self {
        self.amount = Some(Some(amount.into()));
        self
    }

    /// Sends `amount` as `null`, clearing it.
    #[must_use]
    pub fn clear_amount(mut self) -> Self {
        self.amount = Some(None);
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

    /// Sets `sub_lines`.
    #[must_use]
    pub fn sub_lines(mut self, sub_lines: impl Into<Vec<CreditedSubLine>>) -> Self {
        self.sub_lines = Some(sub_lines.into());
        self
    }
}

impl crate::models::codec::Decode for CreditedLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("amount")?;
        let field_1 = fields.required("line")?;
        let field_2 = fields.nullable("quantity")?;
        let field_3 = fields.optional("sub_lines")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            line: field_1,
            quantity: field_2,
            sub_lines: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditedLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amount", &self.amount)?;
        out.put("line", &self.line)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "sub_lines", &self.sub_lines)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditedLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditedLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
