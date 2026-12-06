// this file is @generated
use super::{after_trial::AfterTrial, card_price::CardPrice, plan_ref::PlanRef};

/// A plan of the ladder as its card reads.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PricingCard {
    /// With a trial started today: what is billed each period once it ends, the card's base
    /// price; none when the price is not shown or has no base.
    pub after_trial: Option<AfterTrial>,

    /// Where a sales-led card's button leads.
    pub contact_url: Option<String>,

    /// The label of the card's button.
    pub cta_label: Option<String>,

    /// Where a self-serve card's button leads: the product family's sign-up URL or Meteroid's
    /// hosted checkout, with `plan`, `currency` and `option` (when the plan sells the option
    /// shown) as query parameters. For a card with `price.levels`, append `capacity`, the
    /// `included` of the level picked. Append the visitor's `utm_*` parameters too, so the
    /// purchase is attributed to its campaign. Absent on a sales-led card (see `contact_url`), or
    /// while the product family has no sign-up URL.
    pub cta_url: Option<String>,

    /// Its price is 0 with no other item: nothing to pay.
    pub free: bool,

    /// The price is not shown: `price` is none and the card reads "Custom pricing".
    pub hide_price: bool,

    /// The lines listed on the card.
    pub highlights: Vec<String>,

    /// "Everything in <plan>, plus".
    pub includes_plan_name: Option<String>,

    /// The plan's name.
    pub name: String,

    /// Under the price when the plan does not sell the option shown ("Billed monthly").
    pub option_note: Option<String>,

    /// The aliases of the options the plan sells in the currency.
    pub options: Vec<String>,

    /// The plan, without version or option.
    pub plan: PlanRef,

    /// Highlighted.
    pub popular: bool,

    /// Absent when the plan is not sold in the currency, or its price is hidden.
    pub price: Option<CardPrice>,

    /// Sold by contacting sales.
    pub sales_led: bool,

    /// The plan's listing tagline.
    pub tagline: Option<String>,

    /// The trial's length in days, when the plan has one.
    pub trial_days: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PricingCard {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        free: bool,
        hide_price: bool,
        highlights: Vec<String>,
        name: impl Into<String>,
        options: Vec<String>,
        plan: PlanRef,
        popular: bool,
        sales_led: bool,
    ) -> Self {
        Self {
            after_trial: None,
            contact_url: None,
            cta_label: None,
            cta_url: None,
            free,
            hide_price,
            highlights,
            includes_plan_name: None,
            name: name.into(),
            option_note: None,
            options,
            plan,
            popular,
            price: None,
            sales_led,
            tagline: None,
            trial_days: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PricingCard {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("after_trial")?;
        let field_1 = fields.optional("contact_url")?;
        let field_2 = fields.optional("cta_label")?;
        let field_3 = fields.optional("cta_url")?;
        let field_4 = fields.required("free")?;
        let field_5 = fields.required("hide_price")?;
        let field_6 = fields.required("highlights")?;
        let field_7 = fields.optional("includes_plan_name")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.optional("option_note")?;
        let field_10 = fields.required("options")?;
        let field_11 = fields.required("plan")?;
        let field_12 = fields.required("popular")?;
        let field_13 = fields.optional("price")?;
        let field_14 = fields.required("sales_led")?;
        let field_15 = fields.optional("tagline")?;
        let field_16 = fields.optional("trial_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            after_trial: field_0,
            contact_url: field_1,
            cta_label: field_2,
            cta_url: field_3,
            free: field_4,
            hide_price: field_5,
            highlights: field_6,
            includes_plan_name: field_7,
            name: field_8,
            option_note: field_9,
            options: field_10,
            plan: field_11,
            popular: field_12,
            price: field_13,
            sales_led: field_14,
            tagline: field_15,
            trial_days: field_16,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PricingCard {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "after_trial", &self.after_trial)?;
        crate::models::codec::put_some(out, "contact_url", &self.contact_url)?;
        crate::models::codec::put_some(out, "cta_label", &self.cta_label)?;
        crate::models::codec::put_some(out, "cta_url", &self.cta_url)?;
        out.put("free", &self.free)?;
        out.put("hide_price", &self.hide_price)?;
        out.put("highlights", &self.highlights)?;
        crate::models::codec::put_some(out, "includes_plan_name", &self.includes_plan_name)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "option_note", &self.option_note)?;
        out.put("options", &self.options)?;
        out.put("plan", &self.plan)?;
        out.put("popular", &self.popular)?;
        crate::models::codec::put_some(out, "price", &self.price)?;
        out.put("sales_led", &self.sales_led)?;
        crate::models::codec::put_some(out, "tagline", &self.tagline)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PricingCard {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PricingCard {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
