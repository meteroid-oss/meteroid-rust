// this file is @generated

/// The add-on stays, paid: at `price`, else at its catalog price.
#[derive(Clone, Debug, PartialEq)]
pub struct AddOnKept {
    /// In the subscription's currency, its major unit; the catalog price when absent.
    pub price: Option<rust_decimal::Decimal>,

    /// `keep`: names this variant of `AddOnEnd`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOnKept {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            price: None,
            r#type: "keep".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `price`.
    #[must_use]
    pub fn price(mut self, price: impl Into<rust_decimal::Decimal>) -> Self {
        self.price = Some(price.into());
        self
    }
}

impl crate::models::codec::Decode for AddOnKept {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("price")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            price: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOnKept {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "price", &self.price)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOnKept {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOnKept {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `keep`.
impl Default for AddOnKept {
    fn default() -> Self {
        Self {
            price: Default::default(),
            r#type: "keep".into(),
            extra: serde_json::Map::new(),
        }
    }
}
