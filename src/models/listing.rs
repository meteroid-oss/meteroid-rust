// this file is @generated

/// How the plan reads on its product family's pricing page and self-serve ladder. Live, never
/// versioned.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Listing {
    /// Where a sales-led plan's button leads.
    pub contact_url: Option<String>,

    /// The label of the plan's button on the pricing page; none: the page's default.
    pub cta_label: Option<String>,

    /// A sales-led plan's price stays off the page.
    pub hide_price: bool,

    /// Highlighted on the pricing page.
    pub popular: bool,

    /// Sold by contacting sales: on the page, never self-serve.
    pub sales_led: bool,

    /// Its rung on the self-serve ladder (1 first), the family's pricing page; none: not offered
    /// self-serve, nor on the page.
    pub self_serve_rank: Option<i32>,

    /// A line under the plan's name on the pricing page.
    pub tagline: Option<String>,

    /// Left off pricing pages; still on the self-serve ladder, so its subscribers change plans as
    /// before.
    pub unlisted: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Listing {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(hide_price: bool, popular: bool, sales_led: bool, unlisted: bool) -> Self {
        Self {
            contact_url: None,
            cta_label: None,
            hide_price,
            popular,
            sales_led,
            self_serve_rank: None,
            tagline: None,
            unlisted,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Listing {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("contact_url")?;
        let field_1 = fields.optional("cta_label")?;
        let field_2 = fields.required("hide_price")?;
        let field_3 = fields.required("popular")?;
        let field_4 = fields.required("sales_led")?;
        let field_5 = fields.optional("self_serve_rank")?;
        let field_6 = fields.optional("tagline")?;
        let field_7 = fields.required("unlisted")?;
        let rest = fields.rest()?;
        Ok(Self {
            contact_url: field_0,
            cta_label: field_1,
            hide_price: field_2,
            popular: field_3,
            sales_led: field_4,
            self_serve_rank: field_5,
            tagline: field_6,
            unlisted: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Listing {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "contact_url", &self.contact_url)?;
        crate::models::codec::put_some(out, "cta_label", &self.cta_label)?;
        out.put("hide_price", &self.hide_price)?;
        out.put("popular", &self.popular)?;
        out.put("sales_led", &self.sales_led)?;
        crate::models::codec::put_some(out, "self_serve_rank", &self.self_serve_rank)?;
        crate::models::codec::put_some(out, "tagline", &self.tagline)?;
        out.put("unlisted", &self.unlisted)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Listing {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Listing {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
