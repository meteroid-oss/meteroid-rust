// this file is @generated
use super::{address::Address, country_code::CountryCode, invoicing_entity_id::InvoicingEntityId};

/// A legal entity the tenant invoices from: the seller its invoices and credit notes print, with
/// its own numbering, currency of account and payment providers.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct InvoicingEntity {
    /// ISO 4217: the currency its books are kept in.
    pub accounting_currency: String,

    /// Its address, as its documents print it.
    pub address: Address,

    /// ISO 3166-1 alpha-2: where it is established, which its tax follows.
    pub country: CountryCode,

    /// The tenant's default: the one a customer created without `invoicing.entity` is invoiced
    /// from. One entity of a tenant exactly.
    pub default: bool,

    /// Its id, `ive_…`: what a customer's `invoicing.entity` names.
    pub id: InvoicingEntityId,

    /// The seller's legal name, as its documents print it.
    pub legal_name: String,

    /// Its national register identifier (SIREN/SIRET, HRB…).
    pub legal_number: Option<String>,

    /// Days an invoice is due after it is issued, unless its customer or subscription says
    /// otherwise.
    pub net_terms: i32,

    /// Its VAT or tax registration number.
    pub vat_number: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl InvoicingEntity {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        accounting_currency: impl Into<String>,
        address: Address,
        country: impl Into<CountryCode>,
        default: bool,
        id: impl Into<InvoicingEntityId>,
        legal_name: impl Into<String>,
        net_terms: i32,
    ) -> Self {
        Self {
            accounting_currency: accounting_currency.into(),
            address,
            country: country.into(),
            default,
            id: id.into(),
            legal_name: legal_name.into(),
            legal_number: None,
            net_terms,
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for InvoicingEntity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("accounting_currency")?;
        let field_1 = fields.required("address")?;
        let field_2 = fields.required("country")?;
        let field_3 = fields.required("default")?;
        let field_4 = fields.required("id")?;
        let field_5 = fields.required("legal_name")?;
        let field_6 = fields.optional("legal_number")?;
        let field_7 = fields.required("net_terms")?;
        let field_8 = fields.optional("vat_number")?;
        let rest = fields.rest()?;
        Ok(Self {
            accounting_currency: field_0,
            address: field_1,
            country: field_2,
            default: field_3,
            id: field_4,
            legal_name: field_5,
            legal_number: field_6,
            net_terms: field_7,
            vat_number: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for InvoicingEntity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("accounting_currency", &self.accounting_currency)?;
        out.put("address", &self.address)?;
        out.put("country", &self.country)?;
        out.put("default", &self.default)?;
        out.put("id", &self.id)?;
        out.put("legal_name", &self.legal_name)?;
        crate::models::codec::put_some(out, "legal_number", &self.legal_number)?;
        out.put("net_terms", &self.net_terms)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for InvoicingEntity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for InvoicingEntity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
