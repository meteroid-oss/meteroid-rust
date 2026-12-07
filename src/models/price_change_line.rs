// this file is @generated
use super::price_line_change::PriceLineChange;

/// One of a subscription's prices, before and after the change.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PriceChangeLine {
    pub change: PriceLineChange,

    /// The one amount it is priced by, in the currency's major unit; absent for tiers or
    /// packages, and for a price added.
    pub current: Option<rust_decimal::Decimal>,

    pub name: String,

    /// The same after the change; absent for a price removed.
    pub new: Option<rust_decimal::Decimal>,

    /// Billed by usage: its rate changes, the period's amounts do not show it.
    pub usage: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PriceChangeLine {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(change: impl Into<PriceLineChange>, name: impl Into<String>, usage: bool) -> Self {
        Self {
            change: change.into(),
            current: None,
            name: name.into(),
            new: None,
            usage,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PriceChangeLine {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("change")?;
        let field_1 = fields.optional("current")?;
        let field_2 = fields.required("name")?;
        let field_3 = fields.optional("new")?;
        let field_4 = fields.required("usage")?;
        let rest = fields.rest()?;
        Ok(Self {
            change: field_0,
            current: field_1,
            name: field_2,
            new: field_3,
            usage: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PriceChangeLine {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("change", &self.change)?;
        crate::models::codec::put_some(out, "current", &self.current)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "new", &self.new)?;
        out.put("usage", &self.usage)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PriceChangeLine {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PriceChangeLine {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
