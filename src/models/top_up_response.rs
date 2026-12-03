// this file is @generated
use super::{currency::Currency, top_up_status::TopUpStatus};

/// Where a top-up stands. Its credit is granted once it is paid; `wallet.funded` reports it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct TopUpResponse {
    /// Credit bought, in minor units of `currency`, or of `credit_unit` when set.
    pub amount: i64,

    /// Charged to the payment method, tax included, in minor units of `currency`; absent until a
    /// charge is made.
    pub charged_amount: Option<i64>,

    /// Hosted page where the customer completes the payment; present while it awaits them.
    pub checkout_url: Option<String>,

    /// Set when credits of this credit unit were bought: `amount` is in its minor units.
    pub credit_unit: Option<String>,

    /// The money the top-up is charged in.
    pub currency: Currency,

    /// The invoice documenting the purchase.
    pub invoice_id: Option<String>,

    /// The charge made on the payment method; absent until a charge is made.
    pub payment_transaction_id: Option<String>,

    /// SUCCEEDED once paid; otherwise what the payment is waiting for.
    pub status: TopUpStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TopUpResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, currency: impl Into<Currency>, status: impl Into<TopUpStatus>) -> Self {
        Self {
            amount,
            charged_amount: None,
            checkout_url: None,
            credit_unit: None,
            currency: currency.into(),
            invoice_id: None,
            payment_transaction_id: None,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for TopUpResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("charged_amount")?;
        let field_2 = fields.optional("checkout_url")?;
        let field_3 = fields.optional("credit_unit")?;
        let field_4 = fields.required("currency")?;
        let field_5 = fields.optional("invoice_id")?;
        let field_6 = fields.optional("payment_transaction_id")?;
        let field_7 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            charged_amount: field_1,
            checkout_url: field_2,
            credit_unit: field_3,
            currency: field_4,
            invoice_id: field_5,
            payment_transaction_id: field_6,
            status: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TopUpResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "charged_amount", &self.charged_amount)?;
        crate::models::codec::put_some(out, "checkout_url", &self.checkout_url)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("currency", &self.currency)?;
        out.put("invoice_id", &self.invoice_id)?;
        out.put("payment_transaction_id", &self.payment_transaction_id)?;
        out.put("status", &self.status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TopUpResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TopUpResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
