// this file is @generated
use super::{denomination_input::DenominationInput, unmatched::Unmatched};

/// A card and what it rates, fixed once created; its rates are set with `PATCH …/rates`.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateRateCard {
    /// Unique per tenant, immutable.
    pub code: String,

    /// The credit unit, by id, of a `credit_unit` card.
    pub credit_unit: Option<Option<String>>,

    pub denomination: Option<DenominationInput>,

    /// One to four distinct event properties.
    pub dimensions: Vec<String>,

    /// The metric rated, by code or id: one that adds up (a sum or a count).
    pub metric: String,

    pub name: String,

    /// What usage no key matches does: `hold` (the default) keeps the invoice waiting until it
    /// is rated, `ignore` leaves it unbilled.
    pub on_unmatched: Option<Unmatched>,

    /// Rates are per this many units; 1 when left out.
    pub unit_size: Option<Option<rust_decimal::Decimal>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateRateCard {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        code: impl Into<String>,
        dimensions: Vec<String>,
        metric: impl Into<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            code: code.into(),
            credit_unit: None,
            denomination: None,
            dimensions,
            metric: metric.into(),
            name: name.into(),
            on_unmatched: None,
            unit_size: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(Some(credit_unit.into()));
        self
    }

    /// Sends `credit_unit` as `null`, clearing it.
    #[must_use]
    pub fn clear_credit_unit(mut self) -> Self {
        self.credit_unit = Some(None);
        self
    }

    /// Sets `denomination`.
    #[must_use]
    pub fn denomination(mut self, denomination: impl Into<DenominationInput>) -> Self {
        self.denomination = Some(denomination.into());
        self
    }

    /// Sets `on_unmatched`.
    #[must_use]
    pub fn on_unmatched(mut self, on_unmatched: impl Into<Unmatched>) -> Self {
        self.on_unmatched = Some(on_unmatched.into());
        self
    }

    /// Sets `unit_size`.
    #[must_use]
    pub fn unit_size(mut self, unit_size: impl Into<rust_decimal::Decimal>) -> Self {
        self.unit_size = Some(Some(unit_size.into()));
        self
    }

    /// Sends `unit_size` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_size(mut self) -> Self {
        self.unit_size = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateRateCard {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.nullable("credit_unit")?;
        let field_2 = fields.optional("denomination")?;
        let field_3 = fields.required("dimensions")?;
        let field_4 = fields.required("metric")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.optional("on_unmatched")?;
        let field_7 = fields.nullable("unit_size")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            credit_unit: field_1,
            denomination: field_2,
            dimensions: field_3,
            metric: field_4,
            name: field_5,
            on_unmatched: field_6,
            unit_size: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateRateCard {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "denomination", &self.denomination)?;
        out.put("dimensions", &self.dimensions)?;
        out.put("metric", &self.metric)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "on_unmatched", &self.on_unmatched)?;
        crate::models::codec::put_some(out, "unit_size", &self.unit_size)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateRateCard {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateRateCard {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
