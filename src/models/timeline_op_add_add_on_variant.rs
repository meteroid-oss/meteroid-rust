// this file is @generated
use super::add_on_end_input::AddOnEndInput;

/// An add-on for a window, or one of the subscription's given an end.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineOpAddAddOnVariant {
    /// By its id or its code.
    pub add_on: String,

    /// `remove` when left out.
    pub at_end: Option<AddOnEndInput>,

    /// Exclusive.
    pub end_date: chrono::NaiveDate,

    pub free: Option<bool>,

    pub label: Option<Option<String>>,

    pub prorated: Option<bool>,

    pub quantity: Option<i32>,

    pub reason: Option<Option<String>>,

    pub start_date: chrono::NaiveDate,

    /// One of the subscription's add-ons to end at `end_date`, instead of a new one.
    pub subscription_add_on: Option<Option<String>>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl TimelineOpAddAddOnVariant {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_on: impl Into<String>,
        end_date: chrono::NaiveDate,
        start_date: chrono::NaiveDate,
    ) -> Self {
        Self {
            add_on: add_on.into(),
            at_end: None,
            end_date,
            free: None,
            label: None,
            prorated: None,
            quantity: None,
            reason: None,
            start_date,
            subscription_add_on: None,
            r#type: "add_add_on".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `at_end`.
    #[must_use]
    pub fn at_end(mut self, at_end: impl Into<AddOnEndInput>) -> Self {
        self.at_end = Some(at_end.into());
        self
    }

    /// Sets `free`.
    #[must_use]
    pub fn free(mut self, free: impl Into<bool>) -> Self {
        self.free = Some(free.into());
        self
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

    /// Sets `quantity`.
    #[must_use]
    pub fn quantity(mut self, quantity: impl Into<i32>) -> Self {
        self.quantity = Some(quantity.into());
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

    /// Sets `subscription_add_on`.
    #[must_use]
    pub fn subscription_add_on(mut self, subscription_add_on: impl Into<String>) -> Self {
        self.subscription_add_on = Some(Some(subscription_add_on.into()));
        self
    }

    /// Sends `subscription_add_on` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription_add_on(mut self) -> Self {
        self.subscription_add_on = Some(None);
        self
    }
}

impl crate::models::codec::Decode for TimelineOpAddAddOnVariant {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.optional("at_end")?;
        let field_2 = fields.required("end_date")?;
        let field_3 = fields.optional("free")?;
        let field_4 = fields.nullable("label")?;
        let field_5 = fields.optional("prorated")?;
        let field_6 = fields.optional("quantity")?;
        let field_7 = fields.nullable("reason")?;
        let field_8 = fields.required("start_date")?;
        let field_9 = fields.nullable("subscription_add_on")?;
        let field_10 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            at_end: field_1,
            end_date: field_2,
            free: field_3,
            label: field_4,
            prorated: field_5,
            quantity: field_6,
            reason: field_7,
            start_date: field_8,
            subscription_add_on: field_9,
            r#type: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for TimelineOpAddAddOnVariant {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "at_end", &self.at_end)?;
        out.put("end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "free", &self.free)?;
        crate::models::codec::put_some(out, "label", &self.label)?;
        crate::models::codec::put_some(out, "prorated", &self.prorated)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        out.put("start_date", &self.start_date)?;
        crate::models::codec::put_some(out, "subscription_add_on", &self.subscription_add_on)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for TimelineOpAddAddOnVariant {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for TimelineOpAddAddOnVariant {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
