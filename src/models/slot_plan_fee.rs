// this file is @generated
use super::term_rate::TermRate;

/// Slot-based fee (e.g., per-seat pricing)
#[derive(Clone, Debug, PartialEq)]
pub struct SlotPlanFee {
    pub minimum_count: Option<i32>,

    pub quota: Option<i32>,

    pub rates: Vec<TermRate>,

    pub slot_unit_name: String,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SlotPlanFee {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(rates: Vec<TermRate>, slot_unit_name: impl Into<String>) -> Self {
        Self {
            minimum_count: None,
            quota: None,
            rates,
            slot_unit_name: slot_unit_name.into(),
            r#type: "SLOT".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `minimum_count`.
    #[must_use]
    pub fn minimum_count(mut self, minimum_count: impl Into<i32>) -> Self {
        self.minimum_count = Some(minimum_count.into());
        self
    }

    /// Sets `quota`.
    #[must_use]
    pub fn quota(mut self, quota: impl Into<i32>) -> Self {
        self.quota = Some(quota.into());
        self
    }
}

impl crate::models::codec::Decode for SlotPlanFee {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("minimum_count")?;
        let field_1 = fields.optional("quota")?;
        let field_2 = fields.required("rates")?;
        let field_3 = fields.required("slot_unit_name")?;
        let field_4 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            minimum_count: field_0,
            quota: field_1,
            rates: field_2,
            slot_unit_name: field_3,
            r#type: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SlotPlanFee {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "minimum_count", &self.minimum_count)?;
        crate::models::codec::put_some(out, "quota", &self.quota)?;
        out.put("rates", &self.rates)?;
        out.put("slot_unit_name", &self.slot_unit_name)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SlotPlanFee {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SlotPlanFee {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
