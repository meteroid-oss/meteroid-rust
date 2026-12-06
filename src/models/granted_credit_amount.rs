// this file is @generated
use super::{cadence::Cadence, credits_locked::CreditsLocked, expiry::Expiry};

/// What the owner's credit charges of one kind grant of the unit.
#[derive(Clone, Debug, PartialEq)]
pub struct GrantedCreditAmount {
    /// Credits, the charges' sum; absent when it varies.
    pub amount: Option<rust_decimal::Decimal>,

    /// How often they are granted, as every price granting them bills; absent for those granted
    /// once, or when the prices differ (`cadence_varies`).
    pub cadence: Option<Cadence>,

    pub cadence_varies: bool,

    /// When they expire, as every price granting them says; absent when they never expire, or
    /// when the prices differ (`expiry_varies`).
    pub expires_after: Option<Expiry>,

    pub expiry_varies: bool,

    /// Why the dashboard does not edit them from the grant; absent, it does. Through the API,
    /// edit the charge.
    pub locked: Option<CreditsLocked>,

    /// A price of the charges is not zero: a credit pack, rather than included credits.
    pub paid: bool,

    /// The credits differ between the charge's prices: no single amount.
    pub varies: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GrantedCreditAmount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(cadence_varies: bool, expiry_varies: bool, paid: bool, varies: bool) -> Self {
        Self {
            amount: None,
            cadence: None,
            cadence_varies,
            expires_after: None,
            expiry_varies,
            locked: None,
            paid,
            varies,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `amount`.
    #[must_use]
    pub fn amount(mut self, amount: impl Into<rust_decimal::Decimal>) -> Self {
        self.amount = Some(amount.into());
        self
    }

    /// Sets `cadence`.
    #[must_use]
    pub fn cadence(mut self, cadence: impl Into<Cadence>) -> Self {
        self.cadence = Some(cadence.into());
        self
    }

    /// Sets `expires_after`.
    #[must_use]
    pub fn expires_after(mut self, expires_after: impl Into<Expiry>) -> Self {
        self.expires_after = Some(expires_after.into());
        self
    }

    /// Sets `locked`.
    #[must_use]
    pub fn locked(mut self, locked: impl Into<CreditsLocked>) -> Self {
        self.locked = Some(locked.into());
        self
    }
}

impl crate::models::codec::Decode for GrantedCreditAmount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("amount")?;
        let field_1 = fields.optional("cadence")?;
        let field_2 = fields.required("cadence_varies")?;
        let field_3 = fields.optional("expires_after")?;
        let field_4 = fields.required("expiry_varies")?;
        let field_5 = fields.optional("locked")?;
        let field_6 = fields.required("paid")?;
        let field_7 = fields.required("varies")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            cadence: field_1,
            cadence_varies: field_2,
            expires_after: field_3,
            expiry_varies: field_4,
            locked: field_5,
            paid: field_6,
            varies: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GrantedCreditAmount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "amount", &self.amount)?;
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        out.put("cadence_varies", &self.cadence_varies)?;
        crate::models::codec::put_some(out, "expires_after", &self.expires_after)?;
        out.put("expiry_varies", &self.expiry_varies)?;
        crate::models::codec::put_some(out, "locked", &self.locked)?;
        out.put("paid", &self.paid)?;
        out.put("varies", &self.varies)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GrantedCreditAmount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GrantedCreditAmount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
