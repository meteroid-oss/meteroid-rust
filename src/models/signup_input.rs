// this file is @generated

/// The sign-up plan a new customer starts on, in its currency (else the plan's): the plan a
/// product family's self-serve journey names, free or starting with a trial.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignupInput {
    /// The level of each usage-levels charge of the sign-up plan, by product code, as the usage
    /// it includes: `{"api": "125000"}`. The lowest when left out.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// The product family, by id or code. Left out, the only family with a sign-up plan; refused
    /// when several have one, or none.
    pub product_family: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SignupInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            levels: None,
            product_family: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `levels`.
    #[must_use]
    pub fn levels(
        mut self,
        levels: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.levels = Some(levels.into());
        self
    }

    /// Sets `product_family`.
    #[must_use]
    pub fn product_family(mut self, product_family: impl Into<String>) -> Self {
        self.product_family = Some(Some(product_family.into()));
        self
    }

    /// Sends `product_family` as `null`, clearing it.
    #[must_use]
    pub fn clear_product_family(mut self) -> Self {
        self.product_family = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SignupInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("levels")?;
        let field_1 = fields.nullable("product_family")?;
        let rest = fields.rest()?;
        Ok(Self {
            levels: field_0,
            product_family: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SignupInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "product_family", &self.product_family)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SignupInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SignupInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
