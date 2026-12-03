// this file is @generated
use super::online_method_config::OnlineMethodConfig;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OnlineMethodsConfig {
    pub card: Option<OnlineMethodConfig>,

    pub direct_debit: Option<OnlineMethodConfig>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OnlineMethodsConfig {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            card: None,
            direct_debit: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `card`.
    #[must_use]
    pub fn card(mut self, card: impl Into<OnlineMethodConfig>) -> Self {
        self.card = Some(card.into());
        self
    }

    /// Sets `direct_debit`.
    #[must_use]
    pub fn direct_debit(mut self, direct_debit: impl Into<OnlineMethodConfig>) -> Self {
        self.direct_debit = Some(direct_debit.into());
        self
    }
}

impl crate::models::codec::Decode for OnlineMethodsConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("card")?;
        let field_1 = fields.optional("direct_debit")?;
        let rest = fields.rest()?;
        Ok(Self {
            card: field_0,
            direct_debit: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OnlineMethodsConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "card", &self.card)?;
        crate::models::codec::put_some(out, "direct_debit", &self.direct_debit)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OnlineMethodsConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OnlineMethodsConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
