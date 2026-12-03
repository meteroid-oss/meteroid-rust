// this file is @generated
use super::matrix_row::MatrixRow;

/// Rates by dimension a matrix can hold: per unit, one or two dimensions, each key of exact
/// values, `*` only as the second for a cell of one dimension. Returned for such rates, as before
/// DIMENSION_RATES; other rates are returned as DIMENSION_RATES. Deprecated as input: read as
/// DIMENSION_RATES of exact values.
#[derive(Clone, Debug, PartialEq)]
pub struct MatrixPlanPricing {
    pub rates: Vec<MatrixRow>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MatrixPlanPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rates: Vec<MatrixRow>) -> Self {
        Self {
            rates,
            r#type: "MATRIX".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MatrixPlanPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("rates")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            rates: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MatrixPlanPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("rates", &self.rates)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MatrixPlanPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MatrixPlanPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
