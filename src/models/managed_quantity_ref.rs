// this file is @generated

/// A count each subscription holds and changes (seats), shared by the charges naming it.
#[derive(Clone, Debug, PartialEq)]
pub struct ManagedQuantityRef {
    /// Refused: a subscription sets its starting count.
    pub initial: Option<i32>,

    /// The most units a subscription holds.
    pub max: Option<i32>,

    /// The fewest units a subscription holds.
    pub min: Option<i32>,

    /// The managed quantity, by code or id.
    pub quantity: String,

    /// `managed`: names this variant of `Quantity`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ManagedQuantityRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(quantity: impl Into<String>) -> Self {
        Self {
            initial: None,
            max: None,
            min: None,
            quantity: quantity.into(),
            r#type: "managed".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `initial`.
    #[must_use]
    pub fn initial(mut self, initial: impl Into<i32>) -> Self {
        self.initial = Some(initial.into());
        self
    }

    /// Sets `max`.
    #[must_use]
    pub fn max(mut self, max: impl Into<i32>) -> Self {
        self.max = Some(max.into());
        self
    }

    /// Sets `min`.
    #[must_use]
    pub fn min(mut self, min: impl Into<i32>) -> Self {
        self.min = Some(min.into());
        self
    }
}

impl crate::models::codec::Decode for ManagedQuantityRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("initial")?;
        let field_1 = fields.optional("max")?;
        let field_2 = fields.optional("min")?;
        let field_3 = fields.required("quantity")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            initial: field_0,
            max: field_1,
            min: field_2,
            quantity: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ManagedQuantityRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "initial", &self.initial)?;
        crate::models::codec::put_some(out, "max", &self.max)?;
        crate::models::codec::put_some(out, "min", &self.min)?;
        out.put("quantity", &self.quantity)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ManagedQuantityRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ManagedQuantityRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
