// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceLineUsageBreakdownItem {
    /// Its part of the line's amount before discounts and tax, in minor units.
    pub amount_subtotal: i64,

    /// Its part of `credit_unit.consumed`, on a line priced in a credit unit.
    pub credits_consumed: Option<i64>,

    /// Set on the last item when there are more than 99 values: it sums the rest.
    pub others: Option<bool>,

    /// Usage of this value, in the units the line is priced in.
    pub quantity: rust_decimal::Decimal,

    /// Its part of the tax-included amount quoted, on a line billed from tax-inclusive prices.
    pub quoted_amount_subtotal: Option<i64>,

    /// The property's value; absent for events without it, and for `others`.
    pub value: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceLineUsageBreakdownItem {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount_subtotal: i64, quantity: rust_decimal::Decimal) -> Self {
        Self {
            amount_subtotal,
            credits_consumed: None,
            others: None,
            quantity,
            quoted_amount_subtotal: None,
            value: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceLineUsageBreakdownItem {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount_subtotal")?;
        let field_1 = fields.optional("credits_consumed")?;
        let field_2 = fields.optional("others")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.optional("quoted_amount_subtotal")?;
        let field_5 = fields.optional("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount_subtotal: field_0,
            credits_consumed: field_1,
            others: field_2,
            quantity: field_3,
            quoted_amount_subtotal: field_4,
            value: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceLineUsageBreakdownItem {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount_subtotal", &self.amount_subtotal)?;
        crate::models::codec::put_some(out, "credits_consumed", &self.credits_consumed)?;
        crate::models::codec::put_some(out, "others", &self.others)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(
            out,
            "quoted_amount_subtotal",
            &self.quoted_amount_subtotal,
        )?;
        crate::models::codec::put_some(out, "value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceLineUsageBreakdownItem {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceLineUsageBreakdownItem {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
