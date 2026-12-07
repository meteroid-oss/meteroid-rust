// this file is @generated

/// How the subscription is invoiced.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InvoicingInput {
    /// Invoices are finalized and sent without a review; true when left out.
    pub auto_finalize: Option<Option<bool>>,

    /// Invoices are charged to the customer's payment method; true when left out: the invoicing
    /// entity then needs a payment provider.
    pub charge_automatically: Option<Option<bool>>,

    /// Printed on every invoice.
    pub memo: Option<Option<String>>,

    /// Days an invoice is due after it is issued, 0 to 365; the plan's when left out (due on
    /// receipt when it sells credit).
    pub net_terms: Option<Option<i32>>,

    /// The customer's purchase order number, printed on every invoice.
    pub purchase_order: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoicingInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            auto_finalize: None,
            charge_automatically: None,
            memo: None,
            net_terms: None,
            purchase_order: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `auto_finalize`.
    #[must_use]
    pub fn auto_finalize(mut self, auto_finalize: impl Into<bool>) -> Self {
        self.auto_finalize = Some(Some(auto_finalize.into()));
        self
    }

    /// Sends `auto_finalize` as `null`, clearing it.
    #[must_use]
    pub fn clear_auto_finalize(mut self) -> Self {
        self.auto_finalize = Some(None);
        self
    }

    /// Sets `charge_automatically`.
    #[must_use]
    pub fn charge_automatically(mut self, charge_automatically: impl Into<bool>) -> Self {
        self.charge_automatically = Some(Some(charge_automatically.into()));
        self
    }

    /// Sends `charge_automatically` as `null`, clearing it.
    #[must_use]
    pub fn clear_charge_automatically(mut self) -> Self {
        self.charge_automatically = Some(None);
        self
    }

    /// Sets `memo`.
    #[must_use]
    pub fn memo(mut self, memo: impl Into<String>) -> Self {
        self.memo = Some(Some(memo.into()));
        self
    }

    /// Sends `memo` as `null`, clearing it.
    #[must_use]
    pub fn clear_memo(mut self) -> Self {
        self.memo = Some(None);
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(Some(net_terms.into()));
        self
    }

    /// Sends `net_terms` as `null`, clearing it.
    #[must_use]
    pub fn clear_net_terms(mut self) -> Self {
        self.net_terms = Some(None);
        self
    }

    /// Sets `purchase_order`.
    #[must_use]
    pub fn purchase_order(mut self, purchase_order: impl Into<String>) -> Self {
        self.purchase_order = Some(Some(purchase_order.into()));
        self
    }

    /// Sends `purchase_order` as `null`, clearing it.
    #[must_use]
    pub fn clear_purchase_order(mut self) -> Self {
        self.purchase_order = Some(None);
        self
    }
}

impl crate::models::codec::Decode for InvoicingInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("auto_finalize")?;
        let field_1 = fields.nullable("charge_automatically")?;
        let field_2 = fields.nullable("memo")?;
        let field_3 = fields.nullable("net_terms")?;
        let field_4 = fields.nullable("purchase_order")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_finalize: field_0,
            charge_automatically: field_1,
            memo: field_2,
            net_terms: field_3,
            purchase_order: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoicingInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_finalize", &self.auto_finalize)?;
        crate::models::codec::put_some(out, "charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoicingInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoicingInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
