// this file is @generated
use super::{
    acquisition::Acquisition, address::Address, customer_invoicing_input::CustomerInvoicingInput,
    customer_kind::CustomerKind, customer_tax_input::CustomerTaxInput,
    shipping_address::ShippingAddress,
};

/// A JSON merge patch of a customer (RFC 7396): a field left out is unchanged, `null` clears it,
/// an object (an address, `tax`, `invoicing`, `custom_properties`) is merged field by field, a
/// list is replaced. Every field of the customer as written may be sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateCustomer {
    /// Recorded as on create: a first touch already recorded is kept.
    pub acquisition: Option<Option<Acquisition>>,

    /// Merged part by part; `null` removes the address.
    pub billing_address: Option<Option<Address>>,

    /// One of the tenant's currencies (ISO 4217). Replaced only while the customer has no live
    /// subscription, finalized invoice or credits in it; never removed.
    pub currency: Option<Option<String>>,

    /// Merged by key: `null` removes a property.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The billing email.
    pub email: Option<Option<String>>,

    /// The integrator's own id, unique per tenant; `null` removes it.
    pub external_id: Option<Option<String>>,

    /// The person's given name.
    pub first_name: Option<Option<String>>,

    /// Merged field by field; `emails` and `preferred_locales` are replaced.
    pub invoicing: Option<Option<CustomerInvoicingInput>>,

    /// The person's family name.
    pub last_name: Option<Option<String>>,

    /// A company's name, 1 to 255 characters.
    pub name: Option<Option<String>>,

    /// The customer's phone number.
    pub phone: Option<Option<String>>,

    /// Merged field by field; `null` removes it.
    pub shipping_address: Option<Option<ShippingAddress>>,

    /// Merged field by field; `custom_rates` is replaced.
    pub tax: Option<Option<CustomerTaxInput>>,

    /// A company or a person.
    pub r#type: Option<Option<CustomerKind>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateCustomer {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            acquisition: None,
            billing_address: None,
            currency: None,
            custom_properties: None,
            email: None,
            external_id: None,
            first_name: None,
            invoicing: None,
            last_name: None,
            name: None,
            phone: None,
            shipping_address: None,
            tax: None,
            r#type: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `acquisition`.
    #[must_use]
    pub fn acquisition(mut self, acquisition: impl Into<Acquisition>) -> Self {
        self.acquisition = Some(Some(acquisition.into()));
        self
    }

    /// Sends `acquisition` as `null`, clearing it.
    #[must_use]
    pub fn clear_acquisition(mut self) -> Self {
        self.acquisition = Some(None);
        self
    }

    /// Sets `billing_address`.
    #[must_use]
    pub fn billing_address(mut self, billing_address: impl Into<Address>) -> Self {
        self.billing_address = Some(Some(billing_address.into()));
        self
    }

    /// Sends `billing_address` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_address(mut self) -> Self {
        self.billing_address = Some(None);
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

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
        self
    }

    /// Sets `email`.
    #[must_use]
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.email = Some(Some(email.into()));
        self
    }

    /// Sends `email` as `null`, clearing it.
    #[must_use]
    pub fn clear_email(mut self) -> Self {
        self.email = Some(None);
        self
    }

    /// Sets `external_id`.
    #[must_use]
    pub fn external_id(mut self, external_id: impl Into<String>) -> Self {
        self.external_id = Some(Some(external_id.into()));
        self
    }

    /// Sends `external_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_external_id(mut self) -> Self {
        self.external_id = Some(None);
        self
    }

    /// Sets `first_name`.
    #[must_use]
    pub fn first_name(mut self, first_name: impl Into<String>) -> Self {
        self.first_name = Some(Some(first_name.into()));
        self
    }

    /// Sends `first_name` as `null`, clearing it.
    #[must_use]
    pub fn clear_first_name(mut self) -> Self {
        self.first_name = Some(None);
        self
    }

    /// Sets `invoicing`.
    #[must_use]
    pub fn invoicing(mut self, invoicing: impl Into<CustomerInvoicingInput>) -> Self {
        self.invoicing = Some(Some(invoicing.into()));
        self
    }

    /// Sends `invoicing` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoicing(mut self) -> Self {
        self.invoicing = Some(None);
        self
    }

    /// Sets `last_name`.
    #[must_use]
    pub fn last_name(mut self, last_name: impl Into<String>) -> Self {
        self.last_name = Some(Some(last_name.into()));
        self
    }

    /// Sends `last_name` as `null`, clearing it.
    #[must_use]
    pub fn clear_last_name(mut self) -> Self {
        self.last_name = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `phone`.
    #[must_use]
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.phone = Some(Some(phone.into()));
        self
    }

    /// Sends `phone` as `null`, clearing it.
    #[must_use]
    pub fn clear_phone(mut self) -> Self {
        self.phone = Some(None);
        self
    }

    /// Sets `shipping_address`.
    #[must_use]
    pub fn shipping_address(mut self, shipping_address: impl Into<ShippingAddress>) -> Self {
        self.shipping_address = Some(Some(shipping_address.into()));
        self
    }

    /// Sends `shipping_address` as `null`, clearing it.
    #[must_use]
    pub fn clear_shipping_address(mut self) -> Self {
        self.shipping_address = Some(None);
        self
    }

    /// Sets `tax`.
    #[must_use]
    pub fn tax(mut self, tax: impl Into<CustomerTaxInput>) -> Self {
        self.tax = Some(Some(tax.into()));
        self
    }

    /// Sends `tax` as `null`, clearing it.
    #[must_use]
    pub fn clear_tax(mut self) -> Self {
        self.tax = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<CustomerKind>) -> Self {
        self.r#type = Some(Some(r#type.into()));
        self
    }

    /// Sends `type` as `null`, clearing it.
    #[must_use]
    pub fn clear_type(mut self) -> Self {
        self.r#type = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateCustomer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("acquisition")?;
        let field_1 = fields.nullable("billing_address")?;
        let field_2 = fields.nullable("currency")?;
        let field_3 = fields.nullable("custom_properties")?;
        let field_4 = fields.nullable("email")?;
        let field_5 = fields.nullable("external_id")?;
        let field_6 = fields.nullable("first_name")?;
        let field_7 = fields.nullable("invoicing")?;
        let field_8 = fields.nullable("last_name")?;
        let field_9 = fields.nullable("name")?;
        let field_10 = fields.nullable("phone")?;
        let field_11 = fields.nullable("shipping_address")?;
        let field_12 = fields.nullable("tax")?;
        let field_13 = fields.nullable("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            acquisition: field_0,
            billing_address: field_1,
            currency: field_2,
            custom_properties: field_3,
            email: field_4,
            external_id: field_5,
            first_name: field_6,
            invoicing: field_7,
            last_name: field_8,
            name: field_9,
            phone: field_10,
            shipping_address: field_11,
            tax: field_12,
            r#type: field_13,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateCustomer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "acquisition", &self.acquisition)?;
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "email", &self.email)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        crate::models::codec::put_some(out, "first_name", &self.first_name)?;
        crate::models::codec::put_some(out, "invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "last_name", &self.last_name)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        crate::models::codec::put_some(out, "shipping_address", &self.shipping_address)?;
        crate::models::codec::put_some(out, "tax", &self.tax)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateCustomer {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateCustomer {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
