// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct RequestProduct {
    /// The product, by code or id.
    pub product: String,

    /// Asks for a trial of so many days (1 to 365).
    pub trial_days: Option<Option<i32>>,

    /// `product`: names this variant of `CreateFeatureRequestItem`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RequestProduct {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(product: impl Into<String>) -> Self {
        Self {
            product: product.into(),
            trial_days: None,
            r#type: "product".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `trial_days`.
    #[must_use]
    pub fn trial_days(mut self, trial_days: impl Into<i32>) -> Self {
        self.trial_days = Some(Some(trial_days.into()));
        self
    }

    /// Sends `trial_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_trial_days(mut self) -> Self {
        self.trial_days = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RequestProduct {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("product")?;
        let field_1 = fields.nullable("trial_days")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            product: field_0,
            trial_days: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RequestProduct {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("product", &self.product)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RequestProduct {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RequestProduct {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
