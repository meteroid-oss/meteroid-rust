// this file is @generated
use super::{
    acquisition::Acquisition, address::Address, customer_id::CustomerId,
    customer_invoicing::CustomerInvoicing, customer_kind::CustomerKind, customer_tax::CustomerTax,
    shipping_address::ShippingAddress,
};

/// A customer: who is billed, in one currency, with its addresses, tax and invoicing settings.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Customer {
    /// Where the customer came from; absent when nothing was recorded.
    pub acquisition: Option<Acquisition>,

    /// Archived: kept, with what is linked to it, but left out of lists unless asked.
    pub archived: bool,

    /// When it was archived; absent on a live customer.
    pub archived_at: Option<chrono::DateTime<chrono::Utc>>,

    /// The address printed on its invoices, which its tax is computed from.
    pub billing_address: Option<Address>,

    /// When it was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What the customer is billed in (ISO 4217); absent until its first subscription, invoice
    /// or wallet credit sets it.
    pub currency: Option<String>,

    /// Values of the tenant's customer properties, by key.
    pub custom_properties: std::collections::HashMap<String, serde_json::Value>,

    /// The billing email.
    pub email: Option<String>,

    /// The integrator's own id, unique per tenant; paths take it as the id does.
    pub external_id: Option<String>,

    /// The person's given name; with `last_name`, an individual's name.
    pub first_name: Option<String>,

    /// The customer's id; paths take it, or the external id.
    pub id: CustomerId,

    /// How the customer's invoices are issued and sent.
    pub invoicing: CustomerInvoicing,

    /// The person's family name; with `first_name`, an individual's name.
    pub last_name: Option<String>,

    /// A company's name, or a person's full name.
    pub name: String,

    /// The customer's phone number, as written.
    pub phone: Option<String>,

    /// Where goods are shipped.
    pub shipping_address: Option<ShippingAddress>,

    /// How the customer is taxed, and the identifiers its invoices carry.
    pub tax: CustomerTax,

    /// A company or a person.
    pub r#type: CustomerKind,

    /// When it last changed.
    pub updated_at: chrono::DateTime<chrono::Utc>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Customer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        created_at: chrono::DateTime<chrono::Utc>,
        custom_properties: std::collections::HashMap<String, serde_json::Value>,
        id: impl Into<CustomerId>,
        invoicing: CustomerInvoicing,
        name: impl Into<String>,
        tax: CustomerTax,
        r#type: impl Into<CustomerKind>,
        updated_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            acquisition: None,
            archived,
            archived_at: None,
            billing_address: None,
            created_at,
            currency: None,
            custom_properties,
            email: None,
            external_id: None,
            first_name: None,
            id: id.into(),
            invoicing,
            last_name: None,
            name: name.into(),
            phone: None,
            shipping_address: None,
            tax,
            r#type: r#type.into(),
            updated_at,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Customer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("acquisition")?;
        let field_1 = fields.required("archived")?;
        let field_2 = fields.optional("archived_at")?;
        let field_3 = fields.optional("billing_address")?;
        let field_4 = fields.required("created_at")?;
        let field_5 = fields.optional("currency")?;
        let field_6 = fields.required("custom_properties")?;
        let field_7 = fields.optional("email")?;
        let field_8 = fields.optional("external_id")?;
        let field_9 = fields.optional("first_name")?;
        let field_10 = fields.required("id")?;
        let field_11 = fields.required("invoicing")?;
        let field_12 = fields.optional("last_name")?;
        let field_13 = fields.required("name")?;
        let field_14 = fields.optional("phone")?;
        let field_15 = fields.optional("shipping_address")?;
        let field_16 = fields.required("tax")?;
        let field_17 = fields.required("type")?;
        let field_18 = fields.required("updated_at")?;
        let rest = fields.rest()?;
        Ok(Self {
            acquisition: field_0,
            archived: field_1,
            archived_at: field_2,
            billing_address: field_3,
            created_at: field_4,
            currency: field_5,
            custom_properties: field_6,
            email: field_7,
            external_id: field_8,
            first_name: field_9,
            id: field_10,
            invoicing: field_11,
            last_name: field_12,
            name: field_13,
            phone: field_14,
            shipping_address: field_15,
            tax: field_16,
            r#type: field_17,
            updated_at: field_18,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Customer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "acquisition", &self.acquisition)?;
        out.put("archived", &self.archived)?;
        crate::models::codec::put_some(out, "archived_at", &self.archived_at)?;
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "email", &self.email)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        crate::models::codec::put_some(out, "first_name", &self.first_name)?;
        out.put("id", &self.id)?;
        out.put("invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "last_name", &self.last_name)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        crate::models::codec::put_some(out, "shipping_address", &self.shipping_address)?;
        out.put("tax", &self.tax)?;
        out.put("type", &self.r#type)?;
        out.put("updated_at", &self.updated_at)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Customer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Customer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
