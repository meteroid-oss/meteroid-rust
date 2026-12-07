// this file is @generated
use super::{change_checkout_input::ChangeCheckoutInput, when::When};

/// A move to another plan, option or version.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangePlan {
    /// Sold at a checkout: when the change is an immediate upgrade and the customer can pay
    /// online, it is not made yet; the answer is `checkout_required` with the `checkout` to send
    /// the customer to, and the change is made once it is paid. Otherwise the change is made as
    /// without it. Not with `prices`: a checkout sells the plan's own prices.
    pub checkout: Option<Option<ChangeCheckoutInput>>,

    /// Levels on the new plan, by product code; the level held when the new plan sells it.
    pub levels: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// The option's alias. Left out: the subscription's own alias when the new version sells it in
    /// the subscription's currency, else the option billing on the same period, else the first
    /// sold there. A subscription never changes currency: a version not sold in it is refused.
    pub option: Option<Option<String>>,

    /// The plan moved to, by code or id.
    pub plan: String,

    /// Prices on the new plan, by product code: a charge priced by one amount (a rate, a seat,
    /// a capacity) at its own price, a decimal in the subscription's currency, over the list
    /// price.
    pub prices: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// Seat counts on the new plan, by managed quantity code; the counts held when left out.
    pub quantities: Option<std::collections::HashMap<String, rust_decimal::Decimal>>,

    /// A published version's number; the active one when left out.
    pub version: Option<Option<i32>>,

    /// Required: `immediate` or `period_end`; a downgrade at the period's end only. Left out on a
    /// subscription billing nothing (a free plan, no period to wait for): `immediate`.
    pub when: Option<Option<When>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangePlan {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(plan: impl Into<String>) -> Self {
        Self {
            checkout: None,
            levels: None,
            option: None,
            plan: plan.into(),
            prices: None,
            quantities: None,
            version: None,
            when: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `checkout`.
    #[must_use]
    pub fn checkout(mut self, checkout: impl Into<ChangeCheckoutInput>) -> Self {
        self.checkout = Some(Some(checkout.into()));
        self
    }

    /// Sends `checkout` as `null`, clearing it.
    #[must_use]
    pub fn clear_checkout(mut self) -> Self {
        self.checkout = Some(None);
        self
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

    /// Sets `prices`.
    #[must_use]
    pub fn prices(
        mut self,
        prices: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.prices = Some(prices.into());
        self
    }

    /// Sets `quantities`.
    #[must_use]
    pub fn quantities(
        mut self,
        quantities: impl Into<std::collections::HashMap<String, rust_decimal::Decimal>>,
    ) -> Self {
        self.quantities = Some(quantities.into());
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

    /// Sets `when`.
    #[must_use]
    pub fn when(mut self, when: impl Into<When>) -> Self {
        self.when = Some(Some(when.into()));
        self
    }

    /// Sends `when` as `null`, clearing it.
    #[must_use]
    pub fn clear_when(mut self) -> Self {
        self.when = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ChangePlan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("checkout")?;
        let field_1 = fields.optional("levels")?;
        let field_2 = fields.nullable("option")?;
        let field_3 = fields.required("plan")?;
        let field_4 = fields.optional("prices")?;
        let field_5 = fields.optional("quantities")?;
        let field_6 = fields.nullable("version")?;
        let field_7 = fields.nullable("when")?;
        let rest = fields.rest()?;
        Ok(Self {
            checkout: field_0,
            levels: field_1,
            option: field_2,
            plan: field_3,
            prices: field_4,
            quantities: field_5,
            version: field_6,
            when: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangePlan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "checkout", &self.checkout)?;
        crate::models::codec::put_some(out, "levels", &self.levels)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        out.put("plan", &self.plan)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "quantities", &self.quantities)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::put_some(out, "when", &self.when)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangePlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangePlan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
