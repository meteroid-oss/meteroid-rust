// this file is @generated
use super::{cadence::Cadence, card_extra::CardExtra, card_levels::CardLevels};

/// What a card reads as its price.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CardPrice {
    /// How often it bills; absent for a plan billing only usage or one-time charges.
    pub cadence: Option<Cadence>,

    /// The card's items in the order they read, one of them its `lead`.
    pub extras: Vec<CardExtra>,

    /// The price is the lowest of several levels: "from".
    pub from_lowest: bool,

    /// A decimal string in the page's currency: the card's lead price.
    pub lead_price: rust_decimal::Decimal,

    /// The usage levels a visitor picks between, the card's amount reading the lowest.
    pub levels: Option<CardLevels>,

    /// `lead_price` per month, for a price billed on a longer period.
    pub monthly_equivalent: Option<rust_decimal::Decimal>,

    /// A charge could not be shown: never read as free.
    pub partial: bool,

    /// The percent saved paying `lead_price` each `cadence` rather than the monthly price each
    /// month, whole, rounded down (`"16"`); none unless something is saved.
    pub saving_percent: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CardPrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        extras: Vec<CardExtra>,
        from_lowest: bool,
        lead_price: rust_decimal::Decimal,
        partial: bool,
    ) -> Self {
        Self {
            cadence: None,
            extras,
            from_lowest,
            lead_price,
            levels: None,
            monthly_equivalent: None,
            partial,
            saving_percent: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CardPrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cadence")?;
        let field_1 = fields.required("extras")?;
        let field_2 = fields.required("from_lowest")?;
        let field_3 = fields.required("lead_price")?;
        let field_4 = fields.optional("levels")?;
        let field_5 = fields.optional("monthly_equivalent")?;
        let field_6 = fields.required("partial")?;
        let field_7 = fields.optional("saving_percent")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            extras: field_1,
            from_lowest: field_2,
            lead_price: field_3,
            levels: field_4,
            monthly_equivalent: field_5,
            partial: field_6,
            saving_percent: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CardPrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        out.put("extras", &self.extras)?;
        out.put("from_lowest", &self.from_lowest)?;
        out.put("lead_price", &self.lead_price)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "monthly_equivalent", &self.monthly_equivalent)?;
        out.put("partial", &self.partial)?;
        crate::models::codec::put_some(out, "saving_percent", &self.saving_percent)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CardPrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CardPrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
