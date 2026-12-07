// this file is @generated
use super::{on_decrease::OnDecrease, on_increase::OnIncrease};

/// A managed quantity to create.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateManagedQuantity {
    /// Lowercase letters, digits, `_` and `-`, 64 at most; unique per tenant, immutable.
    pub code: String,

    /// 1 to 255 characters.
    pub name: String,

    /// `at_period_end` when left out.
    pub on_decrease: Option<OnDecrease>,

    /// `immediately` when left out.
    pub on_increase: Option<OnIncrease>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateManagedQuantity {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            name: name.into(),
            on_decrease: None,
            on_increase: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `on_decrease`.
    #[must_use]
    pub fn on_decrease(mut self, on_decrease: impl Into<OnDecrease>) -> Self {
        self.on_decrease = Some(on_decrease.into());
        self
    }

    /// Sets `on_increase`.
    #[must_use]
    pub fn on_increase(mut self, on_increase: impl Into<OnIncrease>) -> Self {
        self.on_increase = Some(on_increase.into());
        self
    }
}

impl crate::models::codec::Decode for CreateManagedQuantity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("name")?;
        let field_2 = fields.optional("on_decrease")?;
        let field_3 = fields.optional("on_increase")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            name: field_1,
            on_decrease: field_2,
            on_increase: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateManagedQuantity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "on_decrease", &self.on_decrease)?;
        crate::models::codec::put_some(out, "on_increase", &self.on_increase)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateManagedQuantity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateManagedQuantity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
