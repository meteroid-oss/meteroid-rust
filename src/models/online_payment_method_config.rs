// this file is @generated
use super::online_methods_config::OnlineMethodsConfig;

#[derive(Clone, Debug, PartialEq)]
pub struct OnlinePaymentMethodConfig {
    /// If None, inherits all online providers from invoicing entity.
    pub config: Option<OnlineMethodsConfig>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OnlinePaymentMethodConfig {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            config: None,
            r#type: "online".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `config`.
    #[must_use]
    pub fn config(mut self, config: impl Into<OnlineMethodsConfig>) -> Self {
        self.config = Some(config.into());
        self
    }
}

impl crate::models::codec::Decode for OnlinePaymentMethodConfig {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("config")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            config: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OnlinePaymentMethodConfig {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "config", &self.config)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OnlinePaymentMethodConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OnlinePaymentMethodConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `online`.
impl Default for OnlinePaymentMethodConfig {
    fn default() -> Self {
        Self {
            config: Default::default(),
            r#type: "online".into(),
            extra: serde_json::Map::new(),
        }
    }
}
