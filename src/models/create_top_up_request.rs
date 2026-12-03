// this file is @generated
use super::{currency::Currency, top_up_collection::TopUpCollection};

/// Credit sold to the customer, charged or invoiced.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateTopUpRequest {
    /// Credit to buy, positive, applying to ALL charges. In minor units of `currency`, charged
    /// one for one without tax: the usage it pays is taxed on the invoice that bills it. With
    /// `credit_unit`, in minor units of that unit (e.g. 500000 is 5,000.00 credits of a unit with
    /// precision 2), charged at the unit's price per credit in the customer's currency, plus tax
    /// under the unit's product.
    pub amount: i64,

    /// CHARGE (default) charges a saved payment method now; SEND_INVOICE issues an invoice and
    /// grants the credit once it is paid.
    pub collection: Option<TopUpCollection>,

    /// Buy credits of this credit unit (its code) instead of money; excludes `currency`. They are
    /// charged in the customer's currency at the customer's agreed price for the unit (the
    /// wallet's `unit_price`), else its list price, plus tax, under the unit's product.
    pub credit_unit: Option<Option<String>>,

    /// Defaults to the customer's currency. SEND_INVOICE sells only in the customer's currency.
    pub currency: Option<Option<Currency>>,

    /// Absolute expiry of the purchased credit; unset never expires.
    pub expires_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// CHARGE only; defaults to the customer's default payment method.
    pub payment_method_id: Option<Option<String>>,

    /// With `credit_unit`: the negotiated price of one credit for this purchase, in major units of
    /// the customer's currency, as a decimal string (e.g. "0.0008"). Defaults to the wallet's
    /// `unit_price` when set, else the list price; the unit must still have a list price in that
    /// currency.
    pub unit_price: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateTopUpRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            collection: None,
            credit_unit: None,
            currency: None,
            expires_at: None,
            payment_method_id: None,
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

    /// Sets `payment_method_id`.
    #[must_use]
    pub fn payment_method_id(mut self, payment_method_id: impl Into<String>) -> Self {
        self.payment_method_id = Some(Some(payment_method_id.into()));
        self
    }

    /// Sends `payment_method_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_method_id(mut self) -> Self {
        self.payment_method_id = Some(None);
        self
    }

    /// Sets `unit_price`.
    #[must_use]
    pub fn unit_price(mut self, unit_price: impl Into<String>) -> Self {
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

impl crate::models::codec::Decode for CreateTopUpRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.optional("collection")?;
        let field_2 = fields.nullable("credit_unit")?;
        let field_3 = fields.nullable("currency")?;
        let field_4 = fields.nullable("expires_at")?;
        let field_5 = fields.nullable("payment_method_id")?;
        let field_6 = fields.nullable("unit_price")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            collection: field_1,
            credit_unit: field_2,
            currency: field_3,
            expires_at: field_4,
            payment_method_id: field_5,
            unit_price: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateTopUpRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "collection", &self.collection)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "expires_at", &self.expires_at)?;
        crate::models::codec::put_some(out, "payment_method_id", &self.payment_method_id)?;
        crate::models::codec::put_some(out, "unit_price", &self.unit_price)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateTopUpRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateTopUpRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
