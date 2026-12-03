// this file is @generated

/// A limit counted from a credit balance: the credit in its unit the deciding subscription can
/// spend, as the check read it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditBalanceExplain {
    pub as_of: chrono::DateTime<chrono::Utc>,

    /// Below 0 once the subscription's usage not invoiced yet exceeds its credit (`live` only);
    /// the level's `remaining` never reads below 0.
    pub balance: rust_decimal::Decimal,

    /// The usage not invoiced yet is taken out (Enterprise); else the balance as invoiced.
    pub live: bool,

    /// Absent without a wallet in the unit, which reads 0.
    pub wallet_id: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditBalanceExplain {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        as_of: chrono::DateTime<chrono::Utc>,
        balance: rust_decimal::Decimal,
        live: bool,
    ) -> Self {
        Self {
            as_of,
            balance,
            live,
            wallet_id: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditBalanceExplain {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("as_of")?;
        let field_1 = fields.required("balance")?;
        let field_2 = fields.required("live")?;
        let field_3 = fields.optional("wallet_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            as_of: field_0,
            balance: field_1,
            live: field_2,
            wallet_id: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditBalanceExplain {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("as_of", &self.as_of)?;
        out.put("balance", &self.balance)?;
        out.put("live", &self.live)?;
        crate::models::codec::put_some(out, "wallet_id", &self.wallet_id)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditBalanceExplain {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditBalanceExplain {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
