// this file is @generated
use super::customer_id::CustomerId;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerEventData {
    pub alias: Option<String>,

    pub billing_email: Option<String>,

    /// Absent until the customer's first subscription, invoice or wallet credit.
    pub currency: Option<String>,

    /// User-defined custom property values, keyed by definition key.
    pub custom_properties: serde_json::Value,

    pub customer_id: CustomerId,

    pub invoicing_emails: Vec<String>,

    pub name: String,

    pub phone: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        custom_properties: serde_json::Value,
        customer_id: impl Into<CustomerId>,
        invoicing_emails: Vec<String>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            alias: None,
            billing_email: None,
            currency: None,
            custom_properties,
            customer_id: customer_id.into(),
            invoicing_emails,
            name: name.into(),
            phone: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("alias")?;
        let field_1 = fields.optional("billing_email")?;
        let field_2 = fields.optional("currency")?;
        let field_3 = fields.required("custom_properties")?;
        let field_4 = fields.required("customer_id")?;
        let field_5 = fields.required("invoicing_emails")?;
        let field_6 = fields.required("name")?;
        let field_7 = fields.optional("phone")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            billing_email: field_1,
            currency: field_2,
            custom_properties: field_3,
            customer_id: field_4,
            invoicing_emails: field_5,
            name: field_6,
            phone: field_7,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "billing_email", &self.billing_email)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("customer_id", &self.customer_id)?;
        out.put("invoicing_emails", &self.invoicing_emails)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
