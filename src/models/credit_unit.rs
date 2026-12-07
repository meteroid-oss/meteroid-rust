// this file is @generated
use super::{credit_unit_id::CreditUnitId, product_ref::ProductRef};

/// A denomination usage is priced and credit granted in instead of money, with its selling price
/// per currency.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditUnit {
    /// No new price, pack or grant may use it; what uses it keeps working.
    pub archived: bool,

    /// 4 to 64 characters A-Z, 0-9 or `_`, starting with a letter; immutable.
    pub code: String,

    pub created_at: chrono::DateTime<chrono::Utc>,

    pub id: CreditUnitId,

    /// "Credit".
    pub name: String,

    /// "Credits".
    pub plural_name: String,

    /// Decimal places of an amount in the unit, 0 to 6; immutable.
    pub precision: i32,

    /// The price of one unit per currency, in its major unit.
    pub prices: std::collections::HashMap<String, rust_decimal::Decimal>,

    /// The product its sales are booked under (tax category, accounting code); none: the unit is
    /// not sold.
    pub product: Option<ProductRef>,

    /// Printed beside amounts in the unit, at most 8 characters.
    pub symbol: Option<String>,

    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditUnit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<CreditUnitId>,
        name: impl Into<String>,
        plural_name: impl Into<String>,
        precision: i32,
        prices: std::collections::HashMap<String, rust_decimal::Decimal>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            created_at,
            id: id.into(),
            name: name.into(),
            plural_name: plural_name.into(),
            precision,
            prices,
            product: None,
            symbol: None,
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditUnit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.required("plural_name")?;
        let field_6 = fields.required("precision")?;
        let field_7 = fields.required("prices")?;
        let field_8 = fields.optional("product")?;
        let field_9 = fields.optional("symbol")?;
        let field_10 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            created_at: field_2,
            id: field_3,
            name: field_4,
            plural_name: field_5,
            precision: field_6,
            prices: field_7,
            product: field_8,
            symbol: field_9,
            updated_at: field_10,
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
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("plural_name", &self.plural_name)?;
        out.put("precision", &self.precision)?;
        out.put("prices", &self.prices)?;
        crate::models::codec::put_some(out, "product", &self.product)?;
        crate::models::codec::put_some(out, "symbol", &self.symbol)?;
        out.put("updated_at", &self.updated_at)?;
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
