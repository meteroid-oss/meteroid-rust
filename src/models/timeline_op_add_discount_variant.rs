// this file is @generated

/// A percentage off one of the subscription's charges for a window.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineOpAddDiscountVariant {
    pub charge: String,

    /// Exclusive.
    pub end_date: chrono::NaiveDate,

    pub label: Option<Option<String>>,

    /// Above 0, at most 100: `"20"` is 20%.
    pub percent: rust_decimal::Decimal,

    pub prorated: Option<bool>,

    pub reason: Option<Option<String>>,

    pub start_date: chrono::NaiveDate,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineOpAddDiscountVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        charge: impl Into<String>,
        end_date: chrono::NaiveDate,
        percent: rust_decimal::Decimal,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            charge: charge.into(),
            end_date,
            label: None,
            percent,
            prorated: None,
            reason: None,
            start_date,
            r#type: "add_discount".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `label`.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(Some(label.into()));
        self
    }

    /// Sends `label` as `null`, clearing it.
    #[must_use]
    pub fn clear_label(mut self) -> Self {
        self.label = Some(None);
        self
    }

    /// Sets `prorated`.
    #[must_use]
    pub fn prorated(mut self, prorated: impl Into<bool>) -> Self {
        self.prorated = Some(prorated.into());
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TimelineOpAddDiscountVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("charge")?;
        let field_1 = fields.required("end_date")?;
        let field_2 = fields.nullable("label")?;
        let field_3 = fields.required("percent")?;
        let field_4 = fields.optional("prorated")?;
        let field_5 = fields.nullable("reason")?;
        let field_6 = fields.required("start_date")?;
        let field_7 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            charge: field_0,
            end_date: field_1,
            label: field_2,
            percent: field_3,
            prorated: field_4,
            reason: field_5,
            start_date: field_6,
            r#type: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineOpAddDiscountVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("charge", &self.charge)?;
        out.put("end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        out.put("percent", &self.percent)?;
        crate::models::codec::put_some(out, "prorated", &self.prorated)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("start_date", &self.start_date)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineOpAddDiscountVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineOpAddDiscountVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
