// this file is @generated
use super::{
    billing_period_enum::BillingPeriodEnum, credit_pack_expiry::CreditPackExpiry,
    credit_pack_rollover::CreditPackRollover,
};

/// Credit pack: charged `unit_price` × `quantity` in advance each billing period, it grants
/// `credit_amount` × `quantity` of credit, in the plan currency or in `credit_unit_id`, once paid.
/// A zero `unit_price` makes it credit included with the plan (promotional). A currency pack
/// priced below its credit (e.g. 500.00 buys 550.00) grants the price paid as paid credit and the
/// difference as promotional bonus credit, which applies before tax.
#[derive(Clone, Debug, PartialEq)]
pub struct CreditPlanFee {
    pub cadence: BillingPeriodEnum,

    pub credit_amount: rust_decimal::Decimal,

    /// The credit unit `credit_amount` is granted in; absent grants the plan currency. The pack is
    /// paid in the plan currency, and taxed when sold if it grants a credit unit.
    pub credit_unit_id: Option<String>,

    /// DAY and MONTH run from payment; BILLING_PERIOD ends with the invoiced period.
    pub expiry: Option<CreditPackExpiry>,

    /// When true, the pack is billed and its credit granted once, on the subscription's first
    /// invoice, instead of every period (e.g. a welcome credit). A plan change grants it on the
    /// next invoice only if the subscription never received a one-time credit of the same
    /// product; credit packs billed every period don't count. Cannot be combined with `rollover`.
    pub once: Option<bool>,

    pub quantity: i32,

    /// Included packs only (unit_price 0) that expire: unspent credit is carried once into a new
    /// grant, spent before the next period's credit.
    pub rollover: Option<CreditPackRollover>,

    pub r#type: String,

    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditPlanFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cadence: impl Into<BillingPeriodEnum>,
        credit_amount: rust_decimal::Decimal,
        quantity: i32,
        unit_price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            cadence: cadence.into(),
            credit_amount,
            credit_unit_id: None,
            expiry: None,
            once: None,
            quantity,
            rollover: None,
            r#type: "CREDIT".into(),
            unit_price,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `credit_unit_id`.
    #[must_use]
    pub fn credit_unit_id(mut self, credit_unit_id: impl Into<String>) -> Self {
        self.credit_unit_id = Some(credit_unit_id.into());
        self
    }

    /// Sets `expiry`.
    #[must_use]
    pub fn expiry(mut self, expiry: impl Into<CreditPackExpiry>) -> Self {
        self.expiry = Some(expiry.into());
        self
    }

    /// Sets `once`.
    #[must_use]
    pub fn once(mut self, once: impl Into<bool>) -> Self {
        self.once = Some(once.into());
        self
    }

    /// Sets `rollover`.
    #[must_use]
    pub fn rollover(mut self, rollover: impl Into<CreditPackRollover>) -> Self {
        self.rollover = Some(rollover.into());
        self
    }
}

impl crate::models::codec::Decode for CreditPlanFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cadence")?;
        let field_1 = fields.required("credit_amount")?;
        let field_2 = fields.optional("credit_unit_id")?;
        let field_3 = fields.optional("expiry")?;
        let field_4 = fields.optional("once")?;
        let field_5 = fields.required("quantity")?;
        let field_6 = fields.optional("rollover")?;
        let field_7 = fields.required("type")?;
        let field_8 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            credit_amount: field_1,
            credit_unit_id: field_2,
            expiry: field_3,
            once: field_4,
            quantity: field_5,
            rollover: field_6,
            r#type: field_7,
            unit_price: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditPlanFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cadence", &self.cadence)?;
        out.put("credit_amount", &self.credit_amount)?;
        crate::models::codec::put_some(out, "credit_unit_id", &self.credit_unit_id)?;
        crate::models::codec::put_some(out, "expiry", &self.expiry)?;
        crate::models::codec::put_some(out, "once", &self.once)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "rollover", &self.rollover)?;
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditPlanFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditPlanFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
