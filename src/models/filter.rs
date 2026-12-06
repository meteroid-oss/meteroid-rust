// this file is @generated
use super::filter_op::FilterOp;

/// Only the events whose `property` matches count. Filters are ANDed; a negation (`not_equal`,
/// `not_in`) leaves out an event without the property.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    pub op: FilterOp,

    /// The event property compared, not blank.
    pub property: String,

    /// The values compared with, one at least.
    pub values: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Filter {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(op: impl Into<FilterOp>, property: impl Into<String>, values: Vec<String>) -> Self {
        Self {
            op: op.into(),
            property: property.into(),
            values,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Filter {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("op")?;
        let field_1 = fields.required("property")?;
        let field_2 = fields.required("values")?;
        let rest = fields.rest()?;
        Ok(Self {
            op: field_0,
            property: field_1,
            values: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Filter {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("op", &self.op)?;
        out.put("property", &self.property)?;
        out.put("values", &self.values)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Filter {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Filter {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
