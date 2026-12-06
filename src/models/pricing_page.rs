// this file is @generated
use super::{
    page_option::PageOption, pricing_card::PricingCard, product_family_ref::ProductFamilyRef,
};

/// A product family's pricing page: its self-serve ladder, one card per plan, priced in one
/// currency and one option.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PricingPage {
    /// One per plan of the ladder sold in the currency or by contacting sales, in ladder order;
    /// none for an unlisted plan (`listing.unlisted`).
    pub cards: Vec<PricingCard>,

    /// The currencies a visitor switches between: those the ladder is sold in.
    pub currencies: Vec<String>,

    /// The currency the page is priced in (ISO 4217).
    pub currency: String,

    /// The product family.
    pub family: ProductFamilyRef,

    /// The product family's name.
    pub name: String,

    /// The alias of the option shown; none when no plan is sold in the currency.
    pub option: Option<String>,

    /// The options a visitor switches between.
    pub options: Vec<PageOption>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PricingPage {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        cards: Vec<PricingCard>,
        currencies: Vec<String>,
        currency: impl Into<String>,
        family: ProductFamilyRef,
        name: impl Into<String>,
        options: Vec<PageOption>,
    ) -> Self {
        Self {
            cards,
            currencies,
            currency: currency.into(),
            family,
            name: name.into(),
            option: None,
            options,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PricingPage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("cards")?;
        let field_1 = fields.required("currencies")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.required("family")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.optional("option")?;
        let field_6 = fields.required("options")?;
        let rest = fields.rest()?;
        Ok(Self {
            cards: field_0,
            currencies: field_1,
            currency: field_2,
            family: field_3,
            name: field_4,
            option: field_5,
            options: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PricingPage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("cards", &self.cards)?;
        out.put("currencies", &self.currencies)?;
        out.put("currency", &self.currency)?;
        out.put("family", &self.family)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        out.put("options", &self.options)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PricingPage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PricingPage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
