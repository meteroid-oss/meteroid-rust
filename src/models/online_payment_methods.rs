// this file is @generated

/// Card and direct debit through the invoicing entity's providers.
#[derive(Clone, Debug, PartialEq)]
pub struct OnlinePaymentMethods {
    /// Whether a card pays; as the invoicing entity offers when left out.
    pub card: Option<bool>,

    /// Whether a direct debit pays; as the invoicing entity offers when left out.
    pub direct_debit: Option<bool>,

    /// `online`: names this variant of `PaymentMethods`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OnlinePaymentMethods {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            card: None,
            direct_debit: None,
            r#type: "online".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `card`.
    #[must_use]
    pub fn card(mut self, card: impl Into<bool>) -> Self {
        self.card = Some(card.into());
        self
    }

    /// Sets `direct_debit`.
    #[must_use]
    pub fn direct_debit(mut self, direct_debit: impl Into<bool>) -> Self {
        self.direct_debit = Some(direct_debit.into());
        self
    }
}

impl crate::models::codec::Decode for OnlinePaymentMethods {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("card")?;
        let field_1 = fields.optional("direct_debit")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            card: field_0,
            direct_debit: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OnlinePaymentMethods {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "card", &self.card)?;
        crate::models::codec::put_some(out, "direct_debit", &self.direct_debit)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OnlinePaymentMethods {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OnlinePaymentMethods {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `online`.
impl Default for OnlinePaymentMethods {
    fn default() -> Self {
        Self {
            card: Default::default(),
            direct_debit: Default::default(),
            r#type: "online".into(),
            extra: serde_json::Map::new(),
        }
    }
}
