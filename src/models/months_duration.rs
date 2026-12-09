// this file is @generated

/// A number of months. A discount lasting them takes a percentage off the days within them of
/// each billing period, a fixed amount once per billing period starting within them.
#[derive(Clone, Debug, PartialEq)]
pub struct MonthsDuration {
    pub months: i32,

    /// `months`: names this variant of `Duration`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MonthsDuration {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(months: i32) -> Self {
        Self {
            months,
            r#type: "months".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for MonthsDuration {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("months")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            months: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MonthsDuration {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("months", &self.months)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MonthsDuration {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MonthsDuration {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
