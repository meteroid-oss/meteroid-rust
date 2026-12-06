// this file is @generated
use super::{credit_overage_price::CreditOveragePrice, granted_credit_amount::GrantedCreditAmount};

/// What a plan version's or an add-on's credit charges grant of a limit's credit unit. Read
/// only: the credits are written on the charges.
#[derive(Clone, Debug, PartialEq)]
pub struct GrantedCredits {
    /// Those granted once, on the subscription's first invoice; absent without one.
    pub once: Option<GrantedCreditAmount>,

    /// A plan version's, when the feature allows overage: one per currency its usage in the
    /// unit is priced in.
    pub overage_prices: Option<Vec<CreditOveragePrice>>,

    /// Included credits and credit packs granted every billing period; absent without one.
    pub per_cycle: Option<GrantedCreditAmount>,

    /// The credit unit, by code.
    pub unit: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl GrantedCredits {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit: impl Into<String>) -> Self {
        Self {
            once: None,
            overage_prices: None,
            per_cycle: None,
            unit: unit.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `once`.
    #[must_use]
    pub fn once(mut self, once: impl Into<GrantedCreditAmount>) -> Self {
        self.once = Some(once.into());
        self
    }

    /// Sets `overage_prices`.
    #[must_use]
    pub fn overage_prices(mut self, overage_prices: impl Into<Vec<CreditOveragePrice>>) -> Self {
        self.overage_prices = Some(overage_prices.into());
        self
    }

    /// Sets `per_cycle`.
    #[must_use]
    pub fn per_cycle(mut self, per_cycle: impl Into<GrantedCreditAmount>) -> Self {
        self.per_cycle = Some(per_cycle.into());
        self
    }
}

impl crate::models::codec::Decode for GrantedCredits {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("once")?;
        let field_1 = fields.optional("overage_prices")?;
        let field_2 = fields.optional("per_cycle")?;
        let field_3 = fields.required("unit")?;
        let rest = fields.rest()?;
        Ok(Self {
            once: field_0,
            overage_prices: field_1,
            per_cycle: field_2,
            unit: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for GrantedCredits {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "once", &self.once)?;
        crate::models::codec::put_some(out, "overage_prices", &self.overage_prices)?;
        crate::models::codec::put_some(out, "per_cycle", &self.per_cycle)?;
        out.put("unit", &self.unit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for GrantedCredits {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for GrantedCredits {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
