// this file is @generated
use super::top_up_collection::TopUpCollection;

/// Credit sold to the customer, charged or invoiced. It is paid credit that pays any charge.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateTopUp {
    /// Credit bought, positive: minor units of the currency, sold one for one untaxed (the usage
    /// it pays is taxed when invoiced); or minor units of `credit_unit`, sold at its price per
    /// credit in the customer's currency, taxed under the unit's product.
    pub amount: i64,

    /// How it is paid; `charge` by default.
    pub collection: Option<TopUpCollection>,

    /// A credit unit (its code) to buy credit of, instead of a currency.
    pub credit_unit: Option<Option<String>>,

    /// The customer's currency when left out; `send_invoice` sells only in it.
    pub currency: Option<Option<String>>,

    /// The credit bought lapses then; never when left out.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// `charge` only, a payment method id; the customer's default when left out. Without one,
    /// the answer carries a `checkout_url` where the customer pays.
    pub payment_method: Option<Option<String>>,

    /// With `credit_unit`: this purchase's price of one credit, a decimal string in major units
    /// of the customer's currency; the customer's agreed price, else the list price, by default.
    pub unit_price: Option<Option<rust_decimal::Decimal>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateTopUp {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            collection: None,
            credit_unit: None,
            currency: None,
            expires_at: None,
            payment_method: None,
            unit_price: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `collection`.
    #[must_use]
    pub fn collection(mut self, collection: impl Into<TopUpCollection>) -> Self {
        self.collection = Some(collection.into());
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

    /// Sets `payment_method`.
    #[must_use]
    pub fn payment_method(mut self, payment_method: impl Into<String>) -> Self {
        self.payment_method = Some(Some(payment_method.into()));
        self
    }

    /// Sends `payment_method` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_method(mut self) -> Self {
        self.payment_method = Some(None);
        self
    }

    /// Sets `unit_price`.
    #[must_use]
    pub fn unit_price(mut self, unit_price: impl Into<rust_decimal::Decimal>) -> Self {
        self.unit_price = Some(Some(unit_price.into()));
        self
    }

    /// Sends `unit_price` as `null`, clearing it.
    #[must_use]
    pub fn clear_unit_price(mut self) -> Self {
        self.unit_price = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateTopUp {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("collection")?;
        let field_2 = fields.nullable("credit_unit")?;
        let field_3 = fields.nullable("currency")?;
        let field_4 = fields.nullable("expires_at")?;
        let field_5 = fields.nullable("payment_method")?;
        let field_6 = fields.nullable("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            collection: field_1,
            credit_unit: field_2,
            currency: field_3,
            expires_at: field_4,
            payment_method: field_5,
            unit_price: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateTopUp {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "collection", &self.collection)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "payment_method", &self.payment_method)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateTopUp {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateTopUp {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
