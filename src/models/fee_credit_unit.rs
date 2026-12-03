// this file is @generated

/// The credit unit a usage fee's amounts are expressed in, with its value in the subscription
/// currency.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct FeeCreditUnit {
    /// The credit unit's code, e.g. `CREDITS`.
    pub code: String,

    /// The credit unit's id (`cun_…`).
    pub credit_unit_id: String,

    /// Decimal places of the unit: credit balances and ledger amounts in it are integers of
    /// 10^-precision credit.
    pub precision: i32,

    /// Subscription-currency major units per credit: the money billed, before tax, for each
    /// credit the customer's balance in the unit does not cover.
    pub rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl FeeCreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        credit_unit_id: impl Into<String>,
        precision: i32,
        rate: rust_decimal::Decimal,
    ) -> Self {
        Self {
            code: code.into(),
            credit_unit_id: credit_unit_id.into(),
            precision,
            rate,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for FeeCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("credit_unit_id")?;
        let field_2 = fields.required("precision")?;
        let field_3 = fields.required("rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            credit_unit_id: field_1,
            precision: field_2,
            rate: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for FeeCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("credit_unit_id", &self.credit_unit_id)?;
        out.put("precision", &self.precision)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for FeeCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FeeCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
