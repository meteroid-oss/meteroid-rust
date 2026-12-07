// this file is @generated

/// Paid by bank transfer.
#[derive(Clone, Debug, PartialEq)]
pub struct BankTransferPayment {
    /// The bank account printed on its invoices; the invoicing entity's when left out.
    pub bank_account: Option<String>,

    /// `bank_transfer`: names this variant of `PaymentMethods`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BankTransferPayment {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            bank_account: None,
            r#type: "bank_transfer".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `bank_account`.
    #[must_use]
    pub fn bank_account(mut self, bank_account: impl Into<String>) -> Self {
        self.bank_account = Some(bank_account.into());
        self
    }
}

impl crate::models::codec::Decode for BankTransferPayment {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("bank_account")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            bank_account: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BankTransferPayment {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "bank_account", &self.bank_account)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BankTransferPayment {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BankTransferPayment {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `bank_transfer`.
impl Default for BankTransferPayment {
    fn default() -> Self {
        Self {
            bank_account: Default::default(),
            r#type: "bank_transfer".into(),
            extra: serde_json::Map::new(),
        }
    }
}
