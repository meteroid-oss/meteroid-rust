// this file is @generated
use super::credit_unit_price::CreditUnitPrice;

/// A tenant-defined denomination usage can be priced or credit granted in, instead of money.
/// `code` and `precision` are immutable once created.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditUnit {
    /// Archived units take no new prices, packs or grants; existing ones keep working.
    pub archived: bool,

    /// Upper-case code naming the unit in wallets, grants and webhooks, e.g. `CREDITS`.
    pub code: String,

    /// The unit's id (`cun_…`).
    pub id: String,

    /// Singular display name, e.g. "Credit".
    pub name: String,

    /// Plural display name, e.g. "Credits".
    pub plural_name: String,

    /// Minor-unit exponent: amounts of this unit are integers of 10^-precision credit.
    pub precision: i32,

    /// The active selling prices, one per currency.
    pub prices: Vec<CreditUnitPrice>,

    /// The product sales of this unit are booked under: their tax category and accounting code.
    /// The unit can be sold (top-ups) only once it is set.
    pub product_id: Option<String>,

    /// Short display symbol, e.g. "cr".
    pub symbol: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        id: impl Into<String>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
        precision: i32,
        prices: Vec<CreditUnitPrice>,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            id: id.into(),
            name: name.into(),
            plural_name: plural_name.into(),
            precision,
            prices,
            product_id: None,
            symbol: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.required("plural_name")?;
        let field_5 = fields.required("precision")?;
        let field_6 = fields.required("prices")?;
        let field_7 = fields.optional("product_id")?;
        let field_8 = fields.optional("symbol")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            id: field_2,
            name: field_3,
            plural_name: field_4,
            precision: field_5,
            prices: field_6,
            product_id: field_7,
            symbol: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditUnit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        out.put("precision", &self.precision)?;
        out.put("prices", &self.prices)?;
        out.put("product_id", &self.product_id)?;
        crate::models::codec::put_some(out, "symbol", &self.symbol)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditUnit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditUnit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
