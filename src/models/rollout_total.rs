// this file is @generated

/// The monthly recurring amounts of the subscriptions that move, in one currency.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RolloutTotal {
    pub after_monthly_amount: i64,

    /// In minor units, coupons taken off and usage aside.
    pub before_monthly_amount: i64,

    pub currency: String,

    pub subscriptions: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutTotal {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        after_monthly_amount: i64,
        before_monthly_amount: i64,
        currency: impl Into<String>,
        subscriptions: i64,
    ) -> Self {
        Self {
            after_monthly_amount,
            before_monthly_amount,
            currency: currency.into(),
            subscriptions,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RolloutTotal {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("after_monthly_amount")?;
        let field_1 = fields.required("before_monthly_amount")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("subscriptions")?;
        let rest = fields.rest()?;
        Ok(Self {
            after_monthly_amount: field_0,
            before_monthly_amount: field_1,
            currency: field_2,
            subscriptions: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RolloutTotal {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("after_monthly_amount", &self.after_monthly_amount)?;
        out.put("before_monthly_amount", &self.before_monthly_amount)?;
        out.put("currency", &self.currency)?;
        out.put("subscriptions", &self.subscriptions)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutTotal {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutTotal {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
