// this file is @generated
use super::{
    address::Address, currency::Currency, custom_tax_rate::CustomTaxRate,
    customer_type::CustomerType, electronic_address::ElectronicAddress,
    invoicing_entity_id::InvoicingEntityId, shipping_address::ShippingAddress,
};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerCreateRequest {
    pub alias: Option<Option<String>>,

    pub billing_address: Option<Option<Address>>,

    pub billing_email: Option<Option<String>>,

    /// BT-10 — the reference the buyer routes invoices by (a Leitweg-ID for German
    /// public bodies). Required by XRechnung.
    pub buyer_reference: Option<Option<String>>,

    pub connected_account_id: Option<Option<String>>,

    /// One of the tenant's currencies. Omitted: the first subscription, invoice or wallet
    /// credit sets it.
    pub currency: Option<Option<Currency>>,

    /// User-defined custom property values, keyed by definition `key`. Validated against the
    /// tenant's `CUSTOMER` property definitions. Omit to leave unset.
    pub custom_properties: Option<serde_json::Value>,

    pub custom_taxes: Option<Vec<CustomTaxRate>>,

    /// `INDIVIDUAL` requires `first_name`, `last_name`, and a billing-address country.
    pub customer_type: Option<CustomerType>,

    /// BT-49 — where the buyer receives e-invoices.
    pub electronic_address: Option<Option<ElectronicAddress>>,

    /// Free-text legal exemption mention surfaced on exempt invoices.
    pub exemption_reason: Option<Option<String>>,

    pub first_name: Option<Option<String>>,

    pub invoicing_emails: Option<Vec<String>>,

    pub invoicing_entity_id: Option<Option<InvoicingEntityId>>,

    /// Deprecated: use `preferred_locales`. Applied only when `preferred_locales` is absent.
    #[deprecated]
    pub invoicing_language: Option<Option<String>>,

    pub is_tax_exempt: Option<Option<bool>>,

    pub last_name: Option<Option<String>>,

    /// BT-47 — the buyer's national register identifier (SIREN/SIRET, HRB).
    pub legal_number: Option<Option<String>>,

    /// Required for `COMPANY`. Ignored for `INDIVIDUAL`: derived from `first_name` + `last_name`.
    pub name: Option<String>,

    pub phone: Option<Option<String>>,

    /// Preferred document languages, most-preferred first (BCP-47 tags, e.g.
    /// `["fr-FR", "en"]`); overrides the invoicing entity default. The first one the
    /// renderer has a template for wins, so an unsupported entry alongside a supported
    /// one just falls through; a list of only unsupported ones is rejected.
    pub preferred_locales: Option<Option<Vec<String>>>,

    pub shipping_address: Option<Option<ShippingAddress>>,

    pub signup_product_family_id: Option<Option<String>>,

    /// Subscribes the customer to the sign-up plan of `signup_product_family_id`, or of the only
    /// product line that has one. Needs the customer portal's self-service.
    pub subscribe_to_signup_plan: Option<bool>,

    pub vat_number: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerCreateRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        #[allow(deprecated)]
        Self {
            alias: None,
            billing_address: None,
            billing_email: None,
            buyer_reference: None,
            connected_account_id: None,
            currency: None,
            custom_properties: None,
            custom_taxes: None,
            customer_type: None,
            electronic_address: None,
            exemption_reason: None,
            first_name: None,
            invoicing_emails: None,
            invoicing_entity_id: None,
            invoicing_language: None,
            is_tax_exempt: None,
            last_name: None,
            legal_number: None,
            name: None,
            phone: None,
            preferred_locales: None,
            shipping_address: None,
            signup_product_family_id: None,
            subscribe_to_signup_plan: None,
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `alias`.
    #[must_use]
    pub fn alias(mut self, alias: impl Into<String>) -> Self {
        self.alias = Some(Some(alias.into()));
        self
    }

    /// Sends `alias` as `null`, clearing it.
    #[must_use]
    pub fn clear_alias(mut self) -> Self {
        self.alias = Some(None);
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

    /// Sets `billing_email`.
    #[must_use]
    pub fn billing_email(mut self, billing_email: impl Into<String>) -> Self {
        self.billing_email = Some(Some(billing_email.into()));
        self
    }

    /// Sends `billing_email` as `null`, clearing it.
    #[must_use]
    pub fn clear_billing_email(mut self) -> Self {
        self.billing_email = Some(None);
        self
    }

    /// Sets `buyer_reference`.
    #[must_use]
    pub fn buyer_reference(mut self, buyer_reference: impl Into<String>) -> Self {
        self.buyer_reference = Some(Some(buyer_reference.into()));
        self
    }

    /// Sends `buyer_reference` as `null`, clearing it.
    #[must_use]
    pub fn clear_buyer_reference(mut self) -> Self {
        self.buyer_reference = Some(None);
        self
    }

    /// Sets `connected_account_id`.
    #[must_use]
    pub fn connected_account_id(mut self, connected_account_id: impl Into<String>) -> Self {
        self.connected_account_id = Some(Some(connected_account_id.into()));
        self
    }

    /// Sends `connected_account_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_connected_account_id(mut self) -> Self {
        self.connected_account_id = Some(None);
        self
    }

    /// Sets `currency`.
    #[must_use]
    pub fn currency(mut self, currency: impl Into<Currency>) -> Self {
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
    pub fn custom_properties(mut self, custom_properties: impl Into<serde_json::Value>) -> Self {
        self.custom_properties = Some(custom_properties.into());
        self
    }

    /// Sets `custom_taxes`.
    #[must_use]
    pub fn custom_taxes(mut self, custom_taxes: impl Into<Vec<CustomTaxRate>>) -> Self {
        self.custom_taxes = Some(custom_taxes.into());
        self
    }

    /// Sets `customer_type`.
    #[must_use]
    pub fn customer_type(mut self, customer_type: impl Into<CustomerType>) -> Self {
        self.customer_type = Some(customer_type.into());
        self
    }

    /// Sets `electronic_address`.
    #[must_use]
    pub fn electronic_address(mut self, electronic_address: impl Into<ElectronicAddress>) -> Self {
        self.electronic_address = Some(Some(electronic_address.into()));
        self
    }

    /// Sends `electronic_address` as `null`, clearing it.
    #[must_use]
    pub fn clear_electronic_address(mut self) -> Self {
        self.electronic_address = Some(None);
        self
    }

    /// Sets `exemption_reason`.
    #[must_use]
    pub fn exemption_reason(mut self, exemption_reason: impl Into<String>) -> Self {
        self.exemption_reason = Some(Some(exemption_reason.into()));
        self
    }

    /// Sends `exemption_reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_exemption_reason(mut self) -> Self {
        self.exemption_reason = Some(None);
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

    /// Sets `invoicing_emails`.
    #[must_use]
    pub fn invoicing_emails(mut self, invoicing_emails: impl Into<Vec<String>>) -> Self {
        self.invoicing_emails = Some(invoicing_emails.into());
        self
    }

    /// Sets `invoicing_entity_id`.
    #[must_use]
    pub fn invoicing_entity_id(
        mut self,
        invoicing_entity_id: impl Into<InvoicingEntityId>,
    ) -> Self {
        self.invoicing_entity_id = Some(Some(invoicing_entity_id.into()));
        self
    }

    /// Sends `invoicing_entity_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoicing_entity_id(mut self) -> Self {
        self.invoicing_entity_id = Some(None);
        self
    }

    /// Sets `invoicing_language`.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn invoicing_language(mut self, invoicing_language: impl Into<String>) -> Self {
        self.invoicing_language = Some(Some(invoicing_language.into()));
        self
    }

    /// Sends `invoicing_language` as `null`, clearing it.
    #[must_use]
    #[deprecated]
    #[allow(deprecated)]
    pub fn clear_invoicing_language(mut self) -> Self {
        self.invoicing_language = Some(None);
        self
    }

    /// Sets `is_tax_exempt`.
    #[must_use]
    pub fn is_tax_exempt(mut self, is_tax_exempt: impl Into<bool>) -> Self {
        self.is_tax_exempt = Some(Some(is_tax_exempt.into()));
        self
    }

    /// Sends `is_tax_exempt` as `null`, clearing it.
    #[must_use]
    pub fn clear_is_tax_exempt(mut self) -> Self {
        self.is_tax_exempt = Some(None);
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

    /// Sets `legal_number`.
    #[must_use]
    pub fn legal_number(mut self, legal_number: impl Into<String>) -> Self {
        self.legal_number = Some(Some(legal_number.into()));
        self
    }

    /// Sends `legal_number` as `null`, clearing it.
    #[must_use]
    pub fn clear_legal_number(mut self) -> Self {
        self.legal_number = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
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

    /// Sets `preferred_locales`.
    #[must_use]
    pub fn preferred_locales(mut self, preferred_locales: impl Into<Vec<String>>) -> Self {
        self.preferred_locales = Some(Some(preferred_locales.into()));
        self
    }

    /// Sends `preferred_locales` as `null`, clearing it.
    #[must_use]
    pub fn clear_preferred_locales(mut self) -> Self {
        self.preferred_locales = Some(None);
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

    /// Sets `signup_product_family_id`.
    #[must_use]
    pub fn signup_product_family_id(mut self, signup_product_family_id: impl Into<String>) -> Self {
        self.signup_product_family_id = Some(Some(signup_product_family_id.into()));
        self
    }

    /// Sends `signup_product_family_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_signup_product_family_id(mut self) -> Self {
        self.signup_product_family_id = Some(None);
        self
    }

    /// Sets `subscribe_to_signup_plan`.
    #[must_use]
    pub fn subscribe_to_signup_plan(mut self, subscribe_to_signup_plan: impl Into<bool>) -> Self {
        self.subscribe_to_signup_plan = Some(subscribe_to_signup_plan.into());
        self
    }

    /// Sets `vat_number`.
    #[must_use]
    pub fn vat_number(mut self, vat_number: impl Into<String>) -> Self {
        self.vat_number = Some(Some(vat_number.into()));
        self
    }

    /// Sends `vat_number` as `null`, clearing it.
    #[must_use]
    pub fn clear_vat_number(mut self) -> Self {
        self.vat_number = Some(None);
        self
    }
}

#[allow(deprecated)]
impl crate::models::codec::Decode for CustomerCreateRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("alias")?;
        let field_1 = fields.nullable("billing_address")?;
        let field_2 = fields.nullable("billing_email")?;
        let field_3 = fields.nullable("buyer_reference")?;
        let field_4 = fields.nullable("connected_account_id")?;
        let field_5 = fields.nullable("currency")?;
        let field_6 = fields.optional("custom_properties")?;
        let field_7 = fields.optional("custom_taxes")?;
        let field_8 = fields.optional("customer_type")?;
        let field_9 = fields.nullable("electronic_address")?;
        let field_10 = fields.nullable("exemption_reason")?;
        let field_11 = fields.nullable("first_name")?;
        let field_12 = fields.optional("invoicing_emails")?;
        let field_13 = fields.nullable("invoicing_entity_id")?;
        let field_14 = fields.nullable("invoicing_language")?;
        let field_15 = fields.nullable("is_tax_exempt")?;
        let field_16 = fields.nullable("last_name")?;
        let field_17 = fields.nullable("legal_number")?;
        let field_18 = fields.optional("name")?;
        let field_19 = fields.nullable("phone")?;
        let field_20 = fields.nullable("preferred_locales")?;
        let field_21 = fields.nullable("shipping_address")?;
        let field_22 = fields.nullable("signup_product_family_id")?;
        let field_23 = fields.optional("subscribe_to_signup_plan")?;
        let field_24 = fields.nullable("vat_number")?;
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
            exemption_reason: field_10,
            first_name: field_11,
            invoicing_emails: field_12,
            invoicing_entity_id: field_13,
            invoicing_language: field_14,
            is_tax_exempt: field_15,
            last_name: field_16,
            legal_number: field_17,
            name: field_18,
            phone: field_19,
            preferred_locales: field_20,
            shipping_address: field_21,
            signup_product_family_id: field_22,
            subscribe_to_signup_plan: field_23,
            vat_number: field_24,
            extra: rest,
        })
    }
}

#[allow(deprecated)]
impl crate::models::codec::Encode for CustomerCreateRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        crate::models::codec::put_some(out, "billing_email", &self.billing_email)?;
        crate::models::codec::put_some(out, "buyer_reference", &self.buyer_reference)?;
        crate::models::codec::put_some(out, "connected_account_id", &self.connected_account_id)?;
        crate::models::codec::put_some(out, "currency", &self.currency)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "custom_taxes", &self.custom_taxes)?;
        crate::models::codec::put_some(out, "customer_type", &self.customer_type)?;
        crate::models::codec::put_some(out, "electronic_address", &self.electronic_address)?;
        crate::models::codec::put_some(out, "exemption_reason", &self.exemption_reason)?;
        crate::models::codec::put_some(out, "first_name", &self.first_name)?;
        crate::models::codec::put_some(out, "invoicing_emails", &self.invoicing_emails)?;
        crate::models::codec::put_some(out, "invoicing_entity_id", &self.invoicing_entity_id)?;
        crate::models::codec::put_some(out, "invoicing_language", &self.invoicing_language)?;
        crate::models::codec::put_some(out, "is_tax_exempt", &self.is_tax_exempt)?;
        crate::models::codec::put_some(out, "last_name", &self.last_name)?;
        crate::models::codec::put_some(out, "legal_number", &self.legal_number)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "phone", &self.phone)?;
        crate::models::codec::put_some(out, "preferred_locales", &self.preferred_locales)?;
        crate::models::codec::put_some(out, "shipping_address", &self.shipping_address)?;
        crate::models::codec::put_some(
            out,
            "signup_product_family_id",
            &self.signup_product_family_id,
        )?;
        crate::models::codec::put_some(
            out,
            "subscribe_to_signup_plan",
            &self.subscribe_to_signup_plan,
        )?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerCreateRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerCreateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
