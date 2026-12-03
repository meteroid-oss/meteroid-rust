// this file is @generated
use super::bank_account_id::BankAccountId;

#[derive(Clone, Debug, PartialEq)]
pub struct BankTransferPaymentMethodConfig {
    pub account_id: Option<BankAccountId>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl BankTransferPaymentMethodConfig {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            account_id: None,
            r#type: "bank_transfer".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `account_id`.
    #[must_use]
    pub fn account_id(mut self, account_id: impl Into<BankAccountId>) -> Self {
        self.account_id = Some(account_id.into());
        self
    }
}

impl crate::models::codec::Decode for BankTransferPaymentMethodConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("account_id")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            account_id: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for BankTransferPaymentMethodConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "account_id", &self.account_id)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for BankTransferPaymentMethodConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for BankTransferPaymentMethodConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `bank_transfer`.
impl Default for BankTransferPaymentMethodConfig {
    fn default() -> Self {
        Self {
            account_id: Default::default(),
            r#type: "bank_transfer".into(),
            extra: serde_json::Map::new(),
        }
    }
}
