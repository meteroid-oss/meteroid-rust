// this file is @generated

/// The credit unit a plan's usage price is expressed in, with its value in the plan currency.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanFeeCreditUnit {
    /// An active credit unit of the tenant (`GET /api/v1/credit-units`).
    pub credit_unit_id: String,

    /// Plan-currency major units per credit (e.g. "0.01"), positive: the money billed for each
    /// credit the customer's balance in the unit does not cover, before tax.
    pub rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanFeeCreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(credit_unit_id: impl Into<String>, rate: rust_decimal::Decimal) -> Self {
        Self {
            credit_unit_id: credit_unit_id.into(),
            rate,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanFeeCreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_unit_id")?;
        let field_1 = fields.required("rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_unit_id: field_0,
            rate: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanFeeCreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_unit_id", &self.credit_unit_id)?;
        out.put("rate", &self.rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanFeeCreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanFeeCreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
