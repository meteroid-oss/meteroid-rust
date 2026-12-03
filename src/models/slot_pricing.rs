// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct SlotPricing {
    pub max_slots: Option<Option<i32>>,

    pub min_slots: Option<Option<i32>>,

    pub r#type: String,

    pub unit_rate: rust_decimal::Decimal,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SlotPricing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(unit_rate: rust_decimal::Decimal) -> Self {
        Self {
            max_slots: None,
            min_slots: None,
            r#type: "SLOT".into(),
            unit_rate,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `max_slots`.
    #[must_use]
    pub fn max_slots(mut self, max_slots: impl Into<i32>) -> Self {
        self.max_slots = Some(Some(max_slots.into()));
        self
    }

    /// Sends `max_slots` as `null`, clearing it.
    #[must_use]
    pub fn clear_max_slots(mut self) -> Self {
        self.max_slots = Some(None);
        self
    }

    /// Sets `min_slots`.
    #[must_use]
    pub fn min_slots(mut self, min_slots: impl Into<i32>) -> Self {
        self.min_slots = Some(Some(min_slots.into()));
        self
    }

    /// Sends `min_slots` as `null`, clearing it.
    #[must_use]
    pub fn clear_min_slots(mut self) -> Self {
        self.min_slots = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SlotPricing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("max_slots")?;
        let field_1 = fields.nullable("min_slots")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("unit_rate")?;
        let rest = fields.rest()?;
        Ok(Self {
            max_slots: field_0,
            min_slots: field_1,
            r#type: field_2,
            unit_rate: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SlotPricing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "max_slots", &self.max_slots)?;
        crate::models::codec::put_some(out, "min_slots", &self.min_slots)?;
        out.put("type", &self.r#type)?;
        out.put("unit_rate", &self.unit_rate)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SlotPricing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SlotPricing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
