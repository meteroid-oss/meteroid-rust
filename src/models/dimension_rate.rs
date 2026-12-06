// this file is @generated

/// A rate of a dimension rates price: the usage whose dimensions match `key`, at `unit_price`.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionRate {
    /// A pattern per dimension, in the order of the price's `dimensions`: a value, a prefix
    /// ending in `*`, or `*`. Two rates never share a key.
    pub key: Vec<String>,

    /// A name for the rate, kept with it.
    pub label: Option<String>,

    /// Per `unit_size` units, a decimal string in the currency's major unit.
    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl DimensionRate {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(key: Vec<String>, unit_price: rust_decimal::Decimal) -> Self {
        Self {
            key,
            label: None,
            unit_price,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl crate::models::codec::Decode for DimensionRate {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("key")?;
        let field_1 = fields.optional("label")?;
        let field_2 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            key: field_0,
            label: field_1,
            unit_price: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for DimensionRate {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("key", &self.key)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for DimensionRate {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for DimensionRate {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
