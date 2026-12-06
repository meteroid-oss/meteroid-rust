// this file is @generated
use super::{applies_to::AppliesTo, cost_input::CostInput, grant_type::GrantType};

/// Credit granted without charging or invoicing.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateCreditGrant {
    /// Positive, in minor units of the currency, or of `credit_unit`.
    pub amount: i64,

    /// What the credit pays; `all` by default.
    pub applies_to: Option<AppliesTo>,

    /// Required for paid credit in a credit unit. Paid currency credit costing less than its
    /// amount is granted as paid for the cost and promotional for the rest (`bonus_grant`).
    pub cost: Option<Option<CostInput>>,

    /// A credit unit (its code) instead of a currency; its credit pays any charge.
    pub credit_unit: Option<Option<String>>,

    /// The customer's currency when left out (and no `credit_unit`).
    pub currency: Option<Option<String>>,

    /// Unspent credit lapses then; never when left out.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// 100 by default; lower is drawn first.
    pub priority: Option<Option<i32>>,

    /// Only these products' charges, by code or id; every product when left out.
    pub products: Option<Option<Vec<String>>>,

    /// Shown on the credit ledger.
    pub reason: Option<Option<String>>,

    /// Your own reference; required for paid credit costing more than zero when the customer's
    /// invoicing entity is French (the invoice or receipt of its payment).
    pub reference: Option<Option<String>>,

    /// The subscription it belongs to, by id or external id: it pays only that subscription's
    /// charges, and lapses when it ends.
    pub subscription: Option<Option<String>>,

    /// `promotional` gives credit; `paid` records credit the customer paid for outside of
    /// Meteroid (nothing is charged nor invoiced). Sell credit with a top-up.
    pub r#type: GrantType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCreditGrant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64, r#type: impl Into<GrantType>) -> Self {
        Self {
            amount,
            applies_to: None,
            cost: None,
            credit_unit: None,
            currency: None,
            expires_at: None,
            priority: None,
            products: None,
            reason: None,
            reference: None,
            subscription: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `applies_to`.
    #[must_use]
    pub fn applies_to(mut self, applies_to: impl Into<AppliesTo>) -> Self {
        self.applies_to = Some(applies_to.into());
        self
    }

    /// Sets `cost`.
    #[must_use]
    pub fn cost(mut self, cost: impl Into<CostInput>) -> Self {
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
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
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

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(Some(products.into()));
        self
    }

    /// Sends `products` as `null`, clearing it.
    #[must_use]
    pub fn clear_products(mut self) -> Self {
        self.products = Some(None);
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

    /// Sets `subscription`.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(Some(subscription.into()));
        self
    }

    /// Sends `subscription` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription(mut self) -> Self {
        self.subscription = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateCreditGrant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("applies_to")?;
        let field_2 = fields.nullable("cost")?;
        let field_3 = fields.nullable("credit_unit")?;
        let field_4 = fields.nullable("currency")?;
        let field_5 = fields.nullable("expires_at")?;
        let field_6 = fields.nullable("priority")?;
        let field_7 = fields.nullable("products")?;
        let field_8 = fields.nullable("reason")?;
        let field_9 = fields.nullable("reference")?;
        let field_10 = fields.nullable("subscription")?;
        let field_11 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            applies_to: field_1,
            cost: field_2,
            credit_unit: field_3,
            currency: field_4,
            expires_at: field_5,
            priority: field_6,
            products: field_7,
            reason: field_8,
            reference: field_9,
            subscription: field_10,
            r#type: field_11,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCreditGrant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "applies_to", &self.applies_to)?;
        crate::models::codec::put_some(out, "cost", &self.cost)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "priority", &self.priority)?;
        crate::models::codec::put_some(out, "products", &self.products)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCreditGrant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCreditGrant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
