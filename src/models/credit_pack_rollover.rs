// this file is @generated
use super::credit_pack_expiry::CreditPackExpiry;

/// Unspent included credit carried once into a new grant when it expires, spent before the next
/// period's credit.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditPackRollover {
    /// Term of the rolled credit from the original expiry: DAY or MONTH.
    pub expiry: CreditPackExpiry,

    /// Cap per pack, in the pack's credit; absent carries all that is left.
    pub max_amount: Option<rust_decimal::Decimal>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditPackRollover {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(expiry: CreditPackExpiry) -> Self {
        Self {
            expiry,
            max_amount: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max_amount`.
    #[must_use]
    pub fn max_amount(mut self, max_amount: impl Into<rust_decimal::Decimal>) -> Self {
        self.max_amount = Some(max_amount.into());
        self
    }
}

impl crate::models::codec::Decode for CreditPackRollover {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("expiry")?;
        let field_1 = fields.optional("max_amount")?;
        let rest = fields.rest()?;
        Ok(Self {
            expiry: field_0,
            max_amount: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditPackRollover {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("expiry", &self.expiry)?;
        crate::models::codec::put_some(out, "max_amount", &self.max_amount)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditPackRollover {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditPackRollover {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
