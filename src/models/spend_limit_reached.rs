// this file is @generated

/// A spend limit whose usage charges reached its amount (Enterprise edition).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SpendLimitReached {
    pub action: String,

    /// In minor units of `currency`.
    pub amount: i64,

    pub currency: String,

    pub id: String,

    /// When the earliest current billing period ends.
    pub resets_at: Option<chrono::NaiveDate>,

    pub set_by: String,

    /// Usage charges of the current billing periods, in minor units.
    pub spend: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SpendLimitReached {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        action: impl Into<String>,
        amount: i64,
        currency: impl Into<String>,
        id: impl Into<String>,
        set_by: impl Into<String>,
        spend: i64,
    ) -> Self {
        Self {
            action: action.into(),
            amount,
            currency: currency.into(),
            id: id.into(),
            resets_at: None,
            set_by: set_by.into(),
            spend,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SpendLimitReached {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("action")?;
        let field_1 = fields.required("amount")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.optional("resets_at")?;
        let field_5 = fields.required("set_by")?;
        let field_6 = fields.required("spend")?;
        let rest = fields.rest()?;
        Ok(Self {
            action: field_0,
            amount: field_1,
            currency: field_2,
            id: field_3,
            resets_at: field_4,
            set_by: field_5,
            spend: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SpendLimitReached {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("action", &self.action)?;
        out.put("amount", &self.amount)?;
        out.put("currency", &self.currency)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "resets_at", &self.resets_at)?;
        out.put("set_by", &self.set_by)?;
        out.put("spend", &self.spend)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SpendLimitReached {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SpendLimitReached {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
