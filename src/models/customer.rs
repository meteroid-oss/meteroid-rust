// this file is @generated
use super::{
    address::Address, currency::Currency, custom_tax_rate::CustomTaxRate, customer_id::CustomerId,
    customer_type::CustomerType, electronic_address::ElectronicAddress,
    invoicing_entity_id::InvoicingEntityId, shipping_address::ShippingAddress,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Customer {
    pub alias: Option<String>,

    pub billing_address: Option<Address>,

    pub billing_email: Option<String>,

    /// BT-10 — the reference the buyer routes invoices by (a Leitweg-ID for German
    /// public bodies). Required by XRechnung.
    pub buyer_reference: Option<String>,

    pub connected_account_id: Option<String>,

    /// The customer's currency; the tenant's reporting currency until its first subscription,
    /// invoice or wallet credit sets one.
    pub currency: Currency,

    /// User-defined custom property values, keyed by definition `key`.
    pub custom_properties: serde_json::Value,

    pub custom_taxes: Vec<CustomTaxRate>,

    pub customer_type: Option<CustomerType>,

    /// BT-49 — where the buyer receives e-invoices.
    pub electronic_address: Option<ElectronicAddress>,

    pub first_name: Option<String>,

    pub id: CustomerId,

    pub invoicing_emails: Vec<String>,

    pub invoicing_entity_id: InvoicingEntityId,

    /// Deprecated: the first entry of `preferred_locales`.
    #[deprecated]
    pub invoicing_language: Option<String>,

    pub last_name: Option<String>,

    /// BT-47 — the buyer's national register identifier (SIREN/SIRET, HRB).
    pub legal_number: Option<String>,

    pub name: String,

    pub phone: Option<String>,

    /// Preferred document languages, most-preferred first (BCP-47 tags, e.g.
    /// `["fr-FR", "en"]`); overrides the invoicing entity default.
    pub preferred_locales: Vec<String>,

    pub shipping_address: Option<ShippingAddress>,

    pub vat_number: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Customer {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        currency: impl Into<Currency>,
        custom_properties: serde_json::Value,
        custom_taxes: Vec<CustomTaxRate>,
        id: impl Into<CustomerId>,
        invoicing_emails: Vec<String>,
        invoicing_entity_id: impl Into<InvoicingEntityId>,
        name: impl Into<String>,
        preferred_locales: Vec<String>,
    ) -> Self {
        #[allow(deprecated)]
        Self {
            alias: None,
            billing_address: None,
            billing_email: None,
            buyer_reference: None,
            connected_account_id: None,
            currency: currency.into(),
            custom_properties,
            custom_taxes,
            customer_type: None,
            electronic_address: None,
            first_name: None,
            id: id.into(),
            invoicing_emails,
            invoicing_entity_id: invoicing_entity_id.into(),
            invoicing_language: None,
            last_name: None,
            legal_number: None,
            name: name.into(),
            phone: None,
            preferred_locales,
            shipping_address: None,
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }
}

#[allow(deprecated)]
impl crate::models::codec::Decode for Customer {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("alias")?;
        let field_1 = fields.optional("billing_address")?;
        let field_2 = fields.optional("billing_email")?;
        let field_3 = fields.optional("buyer_reference")?;
        let field_4 = fields.optional("connected_account_id")?;
        let field_5 = fields.required("currency")?;
        let field_6 = fields.required("custom_properties")?;
        let field_7 = fields.required("custom_taxes")?;
        let field_8 = fields.optional("customer_type")?;
        let field_9 = fields.optional("electronic_address")?;
        let field_10 = fields.optional("first_name")?;
        let field_11 = fields.required("id")?;
        let field_12 = fields.required("invoicing_emails")?;
        let field_13 = fields.required("invoicing_entity_id")?;
        let field_14 = fields.optional("invoicing_language")?;
        let field_15 = fields.optional("last_name")?;
        let field_16 = fields.optional("legal_number")?;
        let field_17 = fields.required("name")?;
        let field_18 = fields.optional("phone")?;
        let field_19 = fields.required("preferred_locales")?;
        let field_20 = fields.optional("shipping_address")?;
        let field_21 = fields.optional("vat_number")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            billing_address: field_1,
            billing_email: field_2,
            buyer_reference: field_3,
            connected_account_id: field_4,
            currency: field_5,
            custom_properties: field_6,
            custom_taxes: field_7,
            customer_type: field_8,
            electronic_address: field_9,
            first_name: field_10,
            id: field_11,
            invoicing_emails: field_12,
            invoicing_entity_id: field_13,
            invoicing_language: field_14,
            last_name: field_15,
            legal_number: field_16,
            name: field_17,
            phone: field_18,
            preferred_locales: field_19,
            shipping_address: field_20,
            vat_number: field_21,
            extra: rest,
        })
    }
}

#[allow(deprecated)]
impl crate::models::codec::Encode for Customer {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        crate::models::codec::put_some(out, "billing_email", &self.billing_email)?;
        crate::models::codec::put_some(out, "buyer_reference", &self.buyer_reference)?;
        crate::models::codec::put_some(out, "connected_account_id", &self.connected_account_id)?;
        out.put("currency", &self.currency)?;
        out.put("custom_properties", &self.custom_properties)?;
        out.put("custom_taxes", &self.custom_taxes)?;
        crate::models::codec::put_some(out, "customer_type", &self.customer_type)?;
        crate::models::codec::put_some(out, "electronic_address", &self.electronic_address)?;
        crate::models::codec::put_some(out, "first_name", &self.first_name)?;
        out.put("id", &self.id)?;
        out.put("invoicing_emails", &self.invoicing_emails)?;
        out.put("invoicing_entity_id", &self.invoicing_entity_id)?;
        crate::models::codec::put_some(out, "invoicing_language", &self.invoicing_language)?;
        crate::models::codec::put_some(out, "last_name", &self.last_name)?;
        crate::models::codec::put_some(out, "legal_number", &self.legal_number)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        out.put("preferred_locales", &self.preferred_locales)?;
        crate::models::codec::put_some(out, "shipping_address", &self.shipping_address)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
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
