// this file is @generated

/// How a usage line priced in a credit unit was paid: the credits it consumed, those the
/// customer's balance in the unit covered, and the rate the rest was billed at.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoiceLineCreditUnit {
    /// The credit unit's code, e.g. `CREDITS`.
    pub code: String,

    /// Credits the usage priced.
    pub consumed: i64,

    /// Of which paid by the customer's credit wallet.
    pub covered: i64,

    /// Credit amounts are integers in 10^-precision credit.
    pub precision: i32,

    /// Invoice-currency major units per credit.
    pub rate: rust_decimal::Decimal,

    /// Credits per usage unit.
    pub unit_price: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoiceLineCreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        consumed: i64,
        covered: i64,
        precision: i32,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            code: code.into(),
            consumed,
            covered,
            precision,
            rate,
            unit_price: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoiceLineCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("consumed")?;
        let field_2 = fields.required("covered")?;
        let field_3 = fields.required("precision")?;
        let field_4 = fields.required("rate")?;
        let field_5 = fields.optional("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            consumed: field_1,
            covered: field_2,
            precision: field_3,
            rate: field_4,
            unit_price: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoiceLineCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("consumed", &self.consumed)?;
        out.put("covered", &self.covered)?;
        out.put("precision", &self.precision)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoiceLineCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoiceLineCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
