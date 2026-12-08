// this file is @generated
use super::{cadence::Cadence, extra_kind::ExtraKind};

/// An item of a card, in the order it reads.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CardExtra {
    /// `price` is per this many units.
    pub block_size: Option<i64>,

    /// How often a recurring item bills.
    pub cadence: Option<Cadence>,

    /// `price` is the lowest rate of its tiers: "from".
    pub from_lowest: bool,

    /// Units free before `price` applies ("3 seats included"), a whole decimal string.
    pub included: Option<rust_decimal::Decimal>,

    /// What it prices.
    pub kind: ExtraKind,

    /// The card's price: the others read beside it.
    pub lead: bool,

    /// The charge's name; empty for the base price.
    pub name: String,

    /// A share of the amount the usage sums, a decimal string: `"0.7"` for 0.7% of it. `price`
    /// is then absent.
    pub percent: Option<rust_decimal::Decimal>,

    /// A decimal string in the page's currency: the base price; per seat or unit; once; a
    /// pack's. Absent for usage at a rate card's or by-dimension rates, and levels whose overage
    /// varies.
    pub price: Option<rust_decimal::Decimal>,

    /// What a unit is called ("seat", "request").
    pub unit: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CardExtra {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        from_lowest: bool,
        kind: impl Into<ExtraKind>,
        lead: bool,
        name: impl Into<String>,
    ) -> Self {
        Self {
            block_size: None,
            cadence: None,
            from_lowest,
            included: None,
            kind: kind.into(),
            lead,
            name: name.into(),
            percent: None,
            price: None,
            unit: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CardExtra {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("block_size")?;
        let field_1 = fields.optional("cadence")?;
        let field_2 = fields.required("from_lowest")?;
        let field_3 = fields.optional("included")?;
        let field_4 = fields.required("kind")?;
        let field_5 = fields.required("lead")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.optional("percent")?;
        let field_8 = fields.optional("price")?;
        let field_9 = fields.optional("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            block_size: field_0,
            cadence: field_1,
            from_lowest: field_2,
            included: field_3,
            kind: field_4,
            lead: field_5,
            name: field_6,
            percent: field_7,
            price: field_8,
            unit: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CardExtra {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "block_size", &self.block_size)?;
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        out.put("from_lowest", &self.from_lowest)?;
        crate::models::codec::put_some(out, "included", &self.included)?;
        out.put("kind", &self.kind)?;
        out.put("lead", &self.lead)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "percent", &self.percent)?;
        crate::models::codec::put_some(out, "price", &self.price)?;
        crate::models::codec::put_some(out, "unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CardExtra {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CardExtra {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
