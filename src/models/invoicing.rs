// this file is @generated

/// How the subscription is invoiced.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Invoicing {
    /// Invoices are finalized and sent without a review.
    pub auto_finalize: bool,

    /// Invoices are charged to the customer's payment method.
    pub charge_automatically: bool,

    /// Printed on every invoice.
    pub memo: Option<String>,

    /// Days an invoice is due after it is issued.
    pub net_terms: i32,

    /// The customer's purchase order number, printed on every invoice.
    pub purchase_order: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Invoicing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(auto_finalize: bool, charge_automatically: bool, net_terms: i32) -> Self {
        Self {
            auto_finalize,
            charge_automatically,
            memo: None,
            net_terms,
            purchase_order: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Invoicing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("auto_finalize")?;
        let field_1 = fields.required("charge_automatically")?;
        let field_2 = fields.optional("memo")?;
        let field_3 = fields.required("net_terms")?;
        let field_4 = fields.optional("purchase_order")?;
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

impl crate::models::codec::Encode for Invoicing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("auto_finalize", &self.auto_finalize)?;
        out.put("charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Invoicing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Invoicing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
