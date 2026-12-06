// this file is @generated
use super::{
    credit_unit_ref::CreditUnitRef, grant_kind::GrantKind, subscription_ref::SubscriptionRef,
};

/// One kind of credit the invoice is expected to draw.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct UpcomingCredit {
    /// In minor units of `currency`, or of `credit_unit`.
    pub amount: i64,

    /// Taken off the charges before tax (promotional credit); otherwise paid on the taxed total.
    pub before_tax: bool,

    /// The credit unit `amount` is in; absent for a currency.
    pub credit_unit: Option<CreditUnitRef>,

    /// Decimal places of `credit_unit`: amounts are integers of 10^-precision credit.
    pub credit_unit_precision: Option<i32>,

    /// The currency of `amount` (ISO 4217); absent for credit in a credit unit.
    pub currency: Option<String>,

    /// The kind of credit.
    pub kind: GrantKind,

    /// "Included with Scale", "Purchased credit", "Free credit" or "Account balance".
    pub label: String,

    /// The subscription the credit belongs to; absent when it pays any of the customer's.
    pub subscription: Option<SubscriptionRef>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpcomingCredit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        amount: i64,
        before_tax: bool,
        kind: impl Into<GrantKind>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            amount,
            before_tax,
            credit_unit: None,
            credit_unit_precision: None,
            currency: None,
            kind: kind.into(),
            label: label.into(),
            subscription: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for UpcomingCredit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.required("before_tax")?;
        let field_2 = fields.optional("credit_unit")?;
        let field_3 = fields.optional("credit_unit_precision")?;
        let field_4 = fields.optional("currency")?;
        let field_5 = fields.required("kind")?;
        let field_6 = fields.required("label")?;
        let field_7 = fields.optional("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            before_tax: field_1,
            credit_unit: field_2,
            credit_unit_precision: field_3,
            currency: field_4,
            kind: field_5,
            label: field_6,
            subscription: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpcomingCredit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        out.put("before_tax", &self.before_tax)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "credit_unit_precision", &self.credit_unit_precision)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("kind", &self.kind)?;
        out.put("label", &self.label)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpcomingCredit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpcomingCredit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
