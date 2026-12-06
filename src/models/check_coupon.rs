// this file is @generated

/// What a code is checked for. With `subscription`, its redemption on that running subscription;
/// else with `plan`, a new subscription's; else the code alone, and the customer's when named.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CheckCoupon {
    /// The add-ons bought with it, by code or id.
    pub add_ons: Option<Vec<String>>,

    /// ISO 4217; with `plan`, the currency the subscription would be sold in when left out.
    pub currency: Option<Option<String>>,

    /// The customer redeeming it, by id or external id: its eligibility and its past
    /// redemptions are checked.
    pub customer: Option<Option<String>>,

    /// With `plan`: the option sold, by alias.
    pub option: Option<Option<String>>,

    /// The plan of a new subscription, by code or id.
    pub plan: Option<Option<String>>,

    /// A running subscription it would be redeemed on, by id or external id; its customer,
    /// plan, currency and add-ons are the subscription's.
    pub subscription: Option<Option<String>>,

    /// With `plan`: a published version's number; the active one when left out.
    pub version: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckCoupon {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_ons: None,
            currency: None,
            customer: None,
            option: None,
            plan: None,
            subscription: None,
            version: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<String>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<String>) -> Self {
        self.currency = Some(Some(currency.into()));
        self
    }

    /// Sends `currency` as `null`, clearing it.
    #[must_use]
    pub fn clear_currency(mut self) -> Self {
        self.currency = Some(None);
        self
    }

    /// Sets `customer`.
    #[must_use]
    pub fn customer(mut self, customer: impl Into<String>) -> Self {
        self.customer = Some(Some(customer.into()));
        self
    }

    /// Sends `customer` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer(mut self) -> Self {
        self.customer = Some(None);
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

    /// Sets `subscription`.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(Some(subscription.into()));
        self
    }

    /// Sends `subscription` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription(mut self) -> Self {
        self.subscription = Some(None);
        self
    }

    /// Sets `version`.
    #[must_use]
    pub fn version(mut self, version: impl Into<i32>) -> Self {
        self.version = Some(Some(version.into()));
        self
    }

    /// Sends `version` as `null`, clearing it.
    #[must_use]
    pub fn clear_version(mut self) -> Self {
        self.version = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CheckCoupon {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.nullable("currency")?;
        let field_2 = fields.nullable("customer")?;
        let field_3 = fields.nullable("option")?;
        let field_4 = fields.nullable("plan")?;
        let field_5 = fields.nullable("subscription")?;
        let field_6 = fields.nullable("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            currency: field_1,
            customer: field_2,
            option: field_3,
            plan: field_4,
            subscription: field_5,
            version: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckCoupon {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "customer", &self.customer)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckCoupon {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckCoupon {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
