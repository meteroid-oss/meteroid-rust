// this file is @generated
use super::matrix_dimension::MatrixDimension;

#[derive(Clone, Debug, PartialEq)]
pub struct MatrixRow {
    pub dimension1: MatrixDimension,

    pub dimension2: Option<MatrixDimension>,

    pub per_unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MatrixRow {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(dimension1: MatrixDimension, per_unit_price: rust_decimal::Decimal) -> Self {
        Self {
            dimension1,
            dimension2: None,
            per_unit_price,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `dimension2`.
    #[must_use]
    pub fn dimension2(mut self, dimension2: impl Into<MatrixDimension>) -> Self {
        self.dimension2 = Some(dimension2.into());
        self
    }
}

impl crate::models::codec::Decode for MatrixRow {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("dimension1")?;
        let field_1 = fields.optional("dimension2")?;
        let field_2 = fields.required("per_unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            dimension1: field_0,
            dimension2: field_1,
            per_unit_price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MatrixRow {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("dimension1", &self.dimension1)?;
        crate::models::codec::put_some(out, "dimension2", &self.dimension2)?;
        out.put("per_unit_price", &self.per_unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MatrixRow {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MatrixRow {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
