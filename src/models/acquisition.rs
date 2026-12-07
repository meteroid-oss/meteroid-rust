// this file is @generated
use super::acquisition_motion::AcquisitionMotion;

/// Where the customer came from. The first touch (`source` to `touched_at`) is kept as first
/// written: a later write leaves a recorded touch unchanged. `motion` and `partner` take the
/// latest value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Acquisition {
    /// The campaign, as `utm_campaign`.
    pub campaign: Option<String>,

    /// The ad or link variant, as `utm_content`.
    pub content: Option<String>,

    /// The first page visited.
    pub landing_page: Option<String>,

    /// The channel, as `utm_medium` (`cpc`, `email`).
    pub medium: Option<String>,

    /// Self-serve, sales or partner. Left out, the activation infers it: partner when a partner
    /// is recorded, sales with a quote or when created in the dashboard, self-serve when created
    /// by a checkout, unknown otherwise.
    pub motion: Option<AcquisitionMotion>,

    /// The partner or marketplace that brought the customer.
    pub partner: Option<String>,

    /// The referring URL.
    pub referrer: Option<String>,

    /// Where the visit came from, as `utm_source` (`google`, `newsletter`).
    pub source: Option<String>,

    /// The paid keyword, as `utm_term`.
    pub term: Option<String>,

    /// When the first touch happened (RFC 3339); when it was recorded if left out.
    pub touched_at: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Acquisition {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            campaign: None,
            content: None,
            landing_page: None,
            medium: None,
            motion: None,
            partner: None,
            referrer: None,
            source: None,
            term: None,
            touched_at: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `campaign`.
    #[must_use]
    pub fn campaign(mut self, campaign: impl Into<String>) -> Self {
        self.campaign = Some(campaign.into());
        self
    }

    /// Sets `content`.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Sets `landing_page`.
    #[must_use]
    pub fn landing_page(mut self, landing_page: impl Into<String>) -> Self {
        self.landing_page = Some(landing_page.into());
        self
    }

    /// Sets `medium`.
    #[must_use]
    pub fn medium(mut self, medium: impl Into<String>) -> Self {
        self.medium = Some(medium.into());
        self
    }

    /// Sets `motion`.
    #[must_use]
    pub fn motion(mut self, motion: impl Into<AcquisitionMotion>) -> Self {
        self.motion = Some(motion.into());
        self
    }

    /// Sets `partner`.
    #[must_use]
    pub fn partner(mut self, partner: impl Into<String>) -> Self {
        self.partner = Some(partner.into());
        self
    }

    /// Sets `referrer`.
    #[must_use]
    pub fn referrer(mut self, referrer: impl Into<String>) -> Self {
        self.referrer = Some(referrer.into());
        self
    }

    /// Sets `source`.
    #[must_use]
    pub fn source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Sets `term`.
    #[must_use]
    pub fn term(mut self, term: impl Into<String>) -> Self {
        self.term = Some(term.into());
        self
    }

    /// Sets `touched_at`.
    #[must_use]
    pub fn touched_at(mut self, touched_at: impl Into<String>) -> Self {
        self.touched_at = Some(touched_at.into());
        self
    }
}

impl crate::models::codec::Decode for Acquisition {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("campaign")?;
        let field_1 = fields.optional("content")?;
        let field_2 = fields.optional("landing_page")?;
        let field_3 = fields.optional("medium")?;
        let field_4 = fields.optional("motion")?;
        let field_5 = fields.optional("partner")?;
        let field_6 = fields.optional("referrer")?;
        let field_7 = fields.optional("source")?;
        let field_8 = fields.optional("term")?;
        let field_9 = fields.optional("touched_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            campaign: field_0,
            content: field_1,
            landing_page: field_2,
            medium: field_3,
            motion: field_4,
            partner: field_5,
            referrer: field_6,
            source: field_7,
            term: field_8,
            touched_at: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Acquisition {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "campaign", &self.campaign)?;
        crate::models::codec::put_some(out, "content", &self.content)?;
        crate::models::codec::put_some(out, "landing_page", &self.landing_page)?;
        crate::models::codec::put_some(out, "medium", &self.medium)?;
        crate::models::codec::put_some(out, "motion", &self.motion)?;
        crate::models::codec::put_some(out, "partner", &self.partner)?;
        crate::models::codec::put_some(out, "referrer", &self.referrer)?;
        crate::models::codec::put_some(out, "source", &self.source)?;
        crate::models::codec::put_some(out, "term", &self.term)?;
        crate::models::codec::put_some(out, "touched_at", &self.touched_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Acquisition {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Acquisition {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
