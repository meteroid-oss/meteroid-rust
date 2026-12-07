// this file is @generated
use super::cadence::Cadence;

/// What the quote bills by cadence, in minor units, before tax.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct QuoteRecurringTotal {
    pub amount: i64,

    /// Absent: billed once.
    pub cadence: Option<Cadence>,

    /// Before the lines' discounts.
    pub list_amount: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl QuoteRecurringTotal {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, list_amount: i64) -> Self {
        Self {
            amount,
            cadence: None,
            list_amount,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for QuoteRecurringTotal {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("cadence")?;
        let field_2 = fields.required("list_amount")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            cadence: field_1,
            list_amount: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for QuoteRecurringTotal {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        out.put("list_amount", &self.list_amount)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for QuoteRecurringTotal {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for QuoteRecurringTotal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
