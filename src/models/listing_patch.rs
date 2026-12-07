// this file is @generated

/// A merge patch of the listing: a field left out is unchanged, `null` clears it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListingPatch {
    /// Where a sales-led plan's button leads.
    pub contact_url: Option<Option<String>>,

    /// The label of the plan's button on the pricing page.
    pub cta_label: Option<Option<String>>,

    /// A sales-led plan's price stays off the page.
    pub hide_price: Option<Option<bool>>,

    /// Highlighted on the pricing page.
    pub popular: Option<Option<bool>>,

    /// Sold by contacting sales: on the page, never self-serve.
    pub sales_led: Option<Option<bool>>,

    /// Its rung on the self-serve ladder, 1 or more; `null` takes it off the ladder.
    pub self_serve_rank: Option<Option<i32>>,

    /// A line under the plan's name on the pricing page.
    pub tagline: Option<Option<String>>,

    /// Left off pricing pages; still on the self-serve ladder, so its subscribers change plans as
    /// before.
    pub unlisted: Option<Option<bool>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ListingPatch {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            contact_url: None,
            cta_label: None,
            hide_price: None,
            popular: None,
            sales_led: None,
            self_serve_rank: None,
            tagline: None,
            unlisted: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `contact_url`.
    #[must_use]
    pub fn contact_url(mut self, contact_url: impl Into<String>) -> Self {
        self.contact_url = Some(Some(contact_url.into()));
        self
    }

    /// Sends `contact_url` as `null`, clearing it.
    #[must_use]
    pub fn clear_contact_url(mut self) -> Self {
        self.contact_url = Some(None);
        self
    }

    /// Sets `cta_label`.
    #[must_use]
    pub fn cta_label(mut self, cta_label: impl Into<String>) -> Self {
        self.cta_label = Some(Some(cta_label.into()));
        self
    }

    /// Sends `cta_label` as `null`, clearing it.
    #[must_use]
    pub fn clear_cta_label(mut self) -> Self {
        self.cta_label = Some(None);
        self
    }

    /// Sets `hide_price`.
    #[must_use]
    pub fn hide_price(mut self, hide_price: impl Into<bool>) -> Self {
        self.hide_price = Some(Some(hide_price.into()));
        self
    }

    /// Sends `hide_price` as `null`, clearing it.
    #[must_use]
    pub fn clear_hide_price(mut self) -> Self {
        self.hide_price = Some(None);
        self
    }

    /// Sets `popular`.
    #[must_use]
    pub fn popular(mut self, popular: impl Into<bool>) -> Self {
        self.popular = Some(Some(popular.into()));
        self
    }

    /// Sends `popular` as `null`, clearing it.
    #[must_use]
    pub fn clear_popular(mut self) -> Self {
        self.popular = Some(None);
        self
    }

    /// Sets `sales_led`.
    #[must_use]
    pub fn sales_led(mut self, sales_led: impl Into<bool>) -> Self {
        self.sales_led = Some(Some(sales_led.into()));
        self
    }

    /// Sends `sales_led` as `null`, clearing it.
    #[must_use]
    pub fn clear_sales_led(mut self) -> Self {
        self.sales_led = Some(None);
        self
    }

    /// Sets `self_serve_rank`.
    #[must_use]
    pub fn self_serve_rank(mut self, self_serve_rank: impl Into<i32>) -> Self {
        self.self_serve_rank = Some(Some(self_serve_rank.into()));
        self
    }

    /// Sends `self_serve_rank` as `null`, clearing it.
    #[must_use]
    pub fn clear_self_serve_rank(mut self) -> Self {
        self.self_serve_rank = Some(None);
        self
    }

    /// Sets `tagline`.
    #[must_use]
    pub fn tagline(mut self, tagline: impl Into<String>) -> Self {
        self.tagline = Some(Some(tagline.into()));
        self
    }

    /// Sends `tagline` as `null`, clearing it.
    #[must_use]
    pub fn clear_tagline(mut self) -> Self {
        self.tagline = Some(None);
        self
    }

    /// Sets `unlisted`.
    #[must_use]
    pub fn unlisted(mut self, unlisted: impl Into<bool>) -> Self {
        self.unlisted = Some(Some(unlisted.into()));
        self
    }

    /// Sends `unlisted` as `null`, clearing it.
    #[must_use]
    pub fn clear_unlisted(mut self) -> Self {
        self.unlisted = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ListingPatch {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("contact_url")?;
        let field_1 = fields.nullable("cta_label")?;
        let field_2 = fields.nullable("hide_price")?;
        let field_3 = fields.nullable("popular")?;
        let field_4 = fields.nullable("sales_led")?;
        let field_5 = fields.nullable("self_serve_rank")?;
        let field_6 = fields.nullable("tagline")?;
        let field_7 = fields.nullable("unlisted")?;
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

impl crate::models::codec::Encode for ListingPatch {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "contact_url", &self.contact_url)?;
        crate::models::codec::put_some(out, "cta_label", &self.cta_label)?;
        crate::models::codec::put_some(out, "hide_price", &self.hide_price)?;
        crate::models::codec::put_some(out, "popular", &self.popular)?;
        crate::models::codec::put_some(out, "sales_led", &self.sales_led)?;
        crate::models::codec::put_some(out, "self_serve_rank", &self.self_serve_rank)?;
        crate::models::codec::put_some(out, "tagline", &self.tagline)?;
        crate::models::codec::put_some(out, "unlisted", &self.unlisted)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ListingPatch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ListingPatch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
