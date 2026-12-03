// this file is @generated
use super::{
    credit_pack_expiry::CreditPackExpiry, credit_pack_rollover::CreditPackRollover,
    credit_pack_unit::CreditPackUnit,
};

/// A credit pack: charged like a fixed fee, it grants `credit_amount` × `quantity` of credit once
/// paid, in the subscription currency or in `credit_unit`. A zero `unit_price` makes it credit
/// included with the plan (promotional). A currency pack priced below its credit grants the price
/// paid as paid credit and the difference as promotional bonus credit, which applies before tax.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CreditFee {
    /// Credit granted per pack, in major units of the subscription currency, or a number of
    /// credits of `credit_unit` when set.
    pub credit_amount: rust_decimal::Decimal,

    /// The credit unit the pack grants; absent grants the subscription currency.
    pub credit_unit: Option<CreditPackUnit>,

    /// How long the granted credit stays spendable; absent never expires. DAY and MONTH run from
    /// payment; BILLING_PERIOD ends with the invoiced period.
    pub expiry: Option<CreditPackExpiry>,

    /// When true, billed and granted once, on the subscription's first invoice, instead of every
    /// period.
    pub once: Option<bool>,

    /// Packs billed and granted each time.
    pub quantity: i32,

    /// Included packs only: unspent credit carried once into a new grant when it expires.
    pub rollover: Option<CreditPackRollover>,

    pub r#type: String,

    /// Price of one pack, in major units of the subscription currency.
    pub unit_price: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        credit_amount: rust_decimal::Decimal,
        quantity: i32,
        unit_price: rust_decimal::Decimal,
    ) -> Self {
        Self {
            credit_amount,
            credit_unit: None,
            expiry: None,
            once: None,
            quantity,
            rollover: None,
            r#type: "CREDIT".into(),
            unit_price,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_amount")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.optional("expiry")?;
        let field_3 = fields.optional("once")?;
        let field_4 = fields.required("quantity")?;
        let field_5 = fields.optional("rollover")?;
        let field_6 = fields.required("type")?;
        let field_7 = fields.required("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_amount: field_0,
            credit_unit: field_1,
            expiry: field_2,
            once: field_3,
            quantity: field_4,
            rollover: field_5,
            r#type: field_6,
            unit_price: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_amount", &self.credit_amount)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "expiry", &self.expiry)?;
        crate::models::codec::put_some(out, "once", &self.once)?;
        out.put("quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "rollover", &self.rollover)?;
        out.put("type", &self.r#type)?;
        out.put("unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
