// this file is @generated
use super::{
    custom_tax_rate::CustomTaxRate, tax_status::TaxStatus, vat_number_status::VatNumberStatus,
};

/// How the customer is taxed, and the identifiers its invoices carry.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerTax {
    /// Tax rates applied to the customer's invoices in place of the computed ones; empty when
    /// the computed ones apply.
    pub custom_rates: Vec<CustomTaxRate>,

    /// The legal mention printed on an exempt customer's invoices.
    pub exemption_reason: Option<String>,

    /// The national register identifier (SIREN/SIRET, HRB…), BT-47 of an e-invoice.
    pub legal_number: Option<String>,

    /// How the customer's invoices are taxed.
    pub status: TaxStatus,

    /// The customer's VAT or tax identification number, printed on its invoices.
    pub vat_number: Option<String>,

    /// The VIES check of `vat_number`; absent when there is none to check.
    pub vat_number_status: Option<VatNumberStatus>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerTax {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(custom_rates: Vec<CustomTaxRate>, status: impl Into<TaxStatus>) -> Self {
        Self {
            custom_rates,
            exemption_reason: None,
            legal_number: None,
            status: status.into(),
            vat_number: None,
            vat_number_status: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerTax {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("custom_rates")?;
        let field_1 = fields.optional("exemption_reason")?;
        let field_2 = fields.optional("legal_number")?;
        let field_3 = fields.required("status")?;
        let field_4 = fields.optional("vat_number")?;
        let field_5 = fields.optional("vat_number_status")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_rates: field_0,
            exemption_reason: field_1,
            legal_number: field_2,
            status: field_3,
            vat_number: field_4,
            vat_number_status: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerTax {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("custom_rates", &self.custom_rates)?;
        crate::models::codec::put_some(out, "exemption_reason", &self.exemption_reason)?;
        crate::models::codec::put_some(out, "legal_number", &self.legal_number)?;
        out.put("status", &self.status)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::put_some(out, "vat_number_status", &self.vat_number_status)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerTax {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerTax {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
