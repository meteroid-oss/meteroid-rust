// this file is @generated

/// A card's price as written: "0.7%", "of what you invoice".
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomCardPrice {
    /// The big figure: "0.7%", "€15,000", "Custom".
    pub amount: String,

    /// The line under it: "per year · up to €3M a year".
    pub detail: Option<String>,

    /// A tooltip on `detail`.
    pub detail_hint: Option<String>,

    /// The lines below, in place of the computed extras.
    pub lines: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomCardPrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: impl Into<String>, lines: Vec<String>) -> Self {
        Self {
            amount: amount.into(),
            detail: None,
            detail_hint: None,
            lines,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomCardPrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("detail")?;
        let field_2 = fields.optional("detail_hint")?;
        let field_3 = fields.required("lines")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            detail: field_1,
            detail_hint: field_2,
            lines: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomCardPrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "detail", &self.detail)?;
        crate::models::codec::put_some(out, "detail_hint", &self.detail_hint)?;
        out.put("lines", &self.lines)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomCardPrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomCardPrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
