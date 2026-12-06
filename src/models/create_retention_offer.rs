// this file is @generated
use super::retention_offer_kind_input::RetentionOfferKindInput;

/// A retention offer. Its kind names what it gives: `coupon` takes `coupon`, `plan_change` takes
/// `plan` and optionally `option`, `catalog_offer` takes `offer`, `contact` none of them.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateRetentionOffer {
    /// A discount coupon, live, by its id or its code.
    pub coupon: Option<Option<String>>,

    /// 1,000 characters at most; empty when left out.
    pub description: Option<Option<String>>,

    pub kind: RetentionOfferKindInput,

    /// An offer of the catalog, live, by its id or its code.
    pub offer: Option<Option<String>>,

    /// An option of the plan shown and sold, by alias.
    pub option: Option<Option<String>>,

    /// A plan with a published version, by its id or its code.
    pub plan: Option<Option<String>>,

    /// 1 to 120 characters.
    pub title: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateRetentionOffer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(kind: impl Into<RetentionOfferKindInput>, title: impl Into<String>) -> Self {
        Self {
            coupon: None,
            description: None,
            kind: kind.into(),
            offer: None,
            option: None,
            plan: None,
            title: title.into(),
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
}

impl crate::models::codec::Decode for CreateRetentionOffer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("coupon")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.required("kind")?;
        let field_3 = fields.nullable("offer")?;
        let field_4 = fields.nullable("option")?;
        let field_5 = fields.nullable("plan")?;
        let field_6 = fields.required("title")?;
        let rest = fields.rest()?;
        Ok(Self {
            coupon: field_0,
            description: field_1,
            kind: field_2,
            offer: field_3,
            option: field_4,
            plan: field_5,
            title: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateRetentionOffer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "coupon", &self.coupon)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("kind", &self.kind)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        out.put("title", &self.title)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateRetentionOffer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateRetentionOffer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
