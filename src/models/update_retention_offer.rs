// this file is @generated

/// A merge patch of a retention offer: a field left out is unchanged, `null` clears it
/// (`description`, `option`). Its kind is fixed: a field of another kind is refused.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateRetentionOffer {
    pub coupon: Option<Option<String>>,

    pub description: Option<Option<String>>,

    pub offer: Option<Option<String>>,

    pub option: Option<Option<String>>,

    pub plan: Option<Option<String>>,

    pub title: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateRetentionOffer {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            coupon: None,
            description: None,
            offer: None,
            option: None,
            plan: None,
            title: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `coupon`.
    #[must_use]
    pub fn coupon(mut self, coupon: impl Into<String>) -> Self {
        self.coupon = Some(Some(coupon.into()));
        self
    }

    /// Sends `coupon` as `null`, clearing it.
    #[must_use]
    pub fn clear_coupon(mut self) -> Self {
        self.coupon = Some(None);
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `offer`.
    #[must_use]
    pub fn offer(mut self, offer: impl Into<String>) -> Self {
        self.offer = Some(Some(offer.into()));
        self
    }

    /// Sends `offer` as `null`, clearing it.
    #[must_use]
    pub fn clear_offer(mut self) -> Self {
        self.offer = Some(None);
        self
    }

    /// Sets `option`.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(Some(option.into()));
        self
    }

    /// Sends `option` as `null`, clearing it.
    #[must_use]
    pub fn clear_option(mut self) -> Self {
        self.option = Some(None);
        self
    }

    /// Sets `plan`.
    #[must_use]
    pub fn plan(mut self, plan: impl Into<String>) -> Self {
        self.plan = Some(Some(plan.into()));
        self
    }

    /// Sends `plan` as `null`, clearing it.
    #[must_use]
    pub fn clear_plan(mut self) -> Self {
        self.plan = Some(None);
        self
    }

    /// Sets `title`.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(Some(title.into()));
        self
    }

    /// Sends `title` as `null`, clearing it.
    #[must_use]
    pub fn clear_title(mut self) -> Self {
        self.title = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateRetentionOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("coupon")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.nullable("offer")?;
        let field_3 = fields.nullable("option")?;
        let field_4 = fields.nullable("plan")?;
        let field_5 = fields.nullable("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon: field_0,
            description: field_1,
            offer: field_2,
            option: field_3,
            plan: field_4,
            title: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateRetentionOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "coupon", &self.coupon)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        crate::models::codec::put_some(out, "title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateRetentionOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateRetentionOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
