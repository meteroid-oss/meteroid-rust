// this file is @generated
use super::subscription_ref::SubscriptionRef;

/// Credit that only one subscription can use.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionCredit {
    /// Its credit on account, in minor units of the wallet.
    pub credit_on_account: i64,

    /// The subscription it pays the charges of.
    pub subscription: SubscriptionRef,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCredit {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(credit_on_account: i64, subscription: SubscriptionRef) -> Self {
        Self {
            credit_on_account,
            subscription,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionCredit {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("credit_on_account")?;
        let field_1 = fields.required("subscription")?;
        let rest = fields.rest()?;
        Ok(Self {
            credit_on_account: field_0,
            subscription: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCredit {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("credit_on_account", &self.credit_on_account)?;
        out.put("subscription", &self.subscription)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCredit {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCredit {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
