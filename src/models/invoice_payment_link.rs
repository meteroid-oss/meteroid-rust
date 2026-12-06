// this file is @generated

/// A link to an invoice's hosted payment page.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoicePaymentLink {
    /// The page the customer pays the invoice on, by the means its invoicing entity's providers
    /// offer. It carries a token: whoever holds it reads and pays this invoice, so send it to the
    /// customer only. It works until 30 days past the due date (120 days past the issue at most,
    /// 10 days from now at least); asked again meanwhile, the same link may be given.
    pub url: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoicePaymentLink {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoicePaymentLink {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("url")?;
        let rest = fields.rest()?;
        Ok(Self {
            url: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoicePaymentLink {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("url", &self.url)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoicePaymentLink {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoicePaymentLink {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
