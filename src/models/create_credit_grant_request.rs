// this file is @generated
use super::{
    credit_applies_to::CreditAppliesTo, credit_cost_request::CreditCostRequest,
    credit_grant_type::CreditGrantType, currency::Currency, product_id::ProductId,
};

/// Credit granted without charging or invoicing.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCreditGrantRequest {
    /// Credit granted, in minor units of `currency`, or of `credit_unit` when set (e.g. 500000
    /// is 5,000.00 credits of a unit with precision 2). Positive.
    pub amount: i64,

    /// Restricts the credit to charges of these products; absent applies to every product.
    /// Combined with `applies_to`. Not available for credit units.
    pub applicable_product_ids: Option<Option<Vec<ProductId>>>,

    /// ALL pays any charge on an invoice; USAGE only usage charges.
    pub applies_to: Option<CreditAppliesTo>,

    /// What the customer paid for the credit, net of tax. Required for PAID credit in a credit
    /// unit; defaults to zero for PROMOTIONAL credit and to `amount` for PAID currency credit.
    /// PAID currency credit cannot cost more than `amount`. When it costs less, the cost is
    /// granted as PAID credit and the rest as a separate PROMOTIONAL bonus grant with the same
    /// expiry, which applies before tax; PAID credit that cost nothing is granted as PROMOTIONAL.
    pub cost: Option<Option<CreditCostRequest>>,

    /// Grants in this credit unit (its code) instead of a currency; excludes `currency`. Credit in
    /// a credit unit pays the usage priced in that unit, so `applies_to` must stay ALL.
    pub credit_unit: Option<Option<String>>,

    /// Defaults to the customer's currency.
    pub currency: Option<Option<Currency>>,

    /// When unspent credit lapses; absent never expires.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Lower values are drawn first among grants of the same type that pay the same charges;
    /// defaults to 100.
    pub priority: Option<Option<i32>>,

    /// Shown on the credit ledger.
    pub reason: Option<Option<String>>,

    /// Your own reference, e.g. a contract or support ticket. Required for PAID credit that cost
    /// more than zero when the customer's invoicing entity is in France: the number of the invoice
    /// or receipt for the payment, as French law requires a supporting document for every
    /// accounting entry. Refused with 400 when missing.
    pub reference: Option<Option<String>>,

    /// The customer's subscription (`sub_…`) the credit belongs to: it pays only that
    /// subscription's charges and lapses when the subscription ends. It must not have ended,
    /// and its currency must be the grant's. Absent pays any of the customer's subscriptions.
    pub subscription_id: Option<Option<String>>,

    /// PROMOTIONAL gives credit for free (a goodwill or marketing grant). PAID records credit
    /// the customer paid for outside of Meteroid: nothing is charged or invoiced, and the grant
    /// is shown as "Paid outside Meteroid". Usage paid with PAID currency credit is taxed on the
    /// invoice that bills it, so do not charge tax on the external sale of currency credit, or
    /// the customer is taxed twice. Credit in a credit unit is the exception: its usage is billed
    /// in credits, untaxed, so tax its sale as you would any other. Use a top-up to sell credit
    /// through Meteroid.
    pub r#type: CreditGrantType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCreditGrantRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, r#type: impl Into<CreditGrantType>) -> Self {
        Self {
            amount,
            applicable_product_ids: None,
            applies_to: None,
            cost: None,
            credit_unit: None,
            currency: None,
            expires_at: None,
            priority: None,
            reason: None,
            reference: None,
            subscription_id: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `applicable_product_ids`.
    #[must_use]
    pub fn applicable_product_ids(
        mut self,
        applicable_product_ids: impl Into<Vec<ProductId>>,
    ) -> Self {
        self.applicable_product_ids = Some(Some(applicable_product_ids.into()));
        self
    }

    /// Sends `applicable_product_ids` as `null`, clearing it.
    #[must_use]
    pub fn clear_applicable_product_ids(mut self) -> Self {
        self.applicable_product_ids = Some(None);
        self
    }

    /// Sets `applies_to`.
    #[must_use]
    pub fn applies_to(mut self, applies_to: impl Into<CreditAppliesTo>) -> Self {
        self.applies_to = Some(applies_to.into());
        self
    }

    /// Sets `cost`.
    #[must_use]
    pub fn cost(mut self, cost: impl Into<CreditCostRequest>) -> Self {
        self.cost = Some(Some(cost.into()));
        self
    }

    /// Sends `cost` as `null`, clearing it.
    #[must_use]
    pub fn clear_cost(mut self) -> Self {
        self.cost = Some(None);
        self
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<String>) -> Self {
        self.credit_unit = Some(Some(credit_unit.into()));
        self
    }

    /// Sends `credit_unit` as `null`, clearing it.
    #[must_use]
    pub fn clear_credit_unit(mut self) -> Self {
        self.credit_unit = Some(None);
        self
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<Currency>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
        self
    }

    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, expires_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.expires_at = Some(Some(expires_at.into()));
        self
    }

    /// Sends `expires_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_expires_at(mut self) -> Self {
        self.expires_at = Some(None);
        self
    }

    /// Sets `priority`.
    #[must_use]
    pub fn priority(mut self, priority: impl Into<i32>) -> Self {
        self.priority = Some(Some(priority.into()));
        self
    }

    /// Sends `priority` as `null`, clearing it.
    #[must_use]
    pub fn clear_priority(mut self) -> Self {
        self.priority = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }

    /// Sets `reference`.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(Some(reference.into()));
        self
    }

    /// Sends `reference` as `null`, clearing it.
    #[must_use]
    pub fn clear_reference(mut self) -> Self {
        self.reference = Some(None);
        self
    }

    /// Sets `subscription_id`.
    #[must_use]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(Some(subscription_id.into()));
        self
    }

    /// Sends `subscription_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription_id(mut self) -> Self {
        self.subscription_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCreditGrantRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.nullable("applicable_product_ids")?;
        let field_2 = fields.optional("applies_to")?;
        let field_3 = fields.nullable("cost")?;
        let field_4 = fields.nullable("credit_unit")?;
        let field_5 = fields.nullable("currency")?;
        let field_6 = fields.nullable("expires_at")?;
        let field_7 = fields.nullable("priority")?;
        let field_8 = fields.nullable("reason")?;
        let field_9 = fields.nullable("reference")?;
        let field_10 = fields.nullable("subscription_id")?;
        let field_11 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applicable_product_ids: field_1,
            applies_to: field_2,
            cost: field_3,
            credit_unit: field_4,
            currency: field_5,
            expires_at: field_6,
            priority: field_7,
            reason: field_8,
            reference: field_9,
            subscription_id: field_10,
            r#type: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCreditGrantRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(
            out,
            "applicable_product_ids",
            &self.applicable_product_ids,
        )?;
        crate::models::codec::put_some(out, "applies_to", &self.applies_to)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "priority", &self.priority)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCreditGrantRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCreditGrantRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
