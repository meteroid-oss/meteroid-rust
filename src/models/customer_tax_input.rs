// this file is @generated
use super::{custom_tax_rate::CustomTaxRate, tax_status::TaxStatus};

/// How the customer is taxed, as written; every field may be left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerTaxInput {
    /// Tax rates applied to the customer's invoices in place of the computed ones; none by
    /// default.
    pub custom_rates: Option<Vec<CustomTaxRate>>,

    /// The legal mention printed on an exempt customer's invoices.
    pub exemption_reason: Option<Option<String>>,

    /// The national register identifier (SIREN/SIRET, HRB…), BT-47 of an e-invoice.
    pub legal_number: Option<Option<String>>,

    /// How the customer's invoices are taxed; `taxable` by default.
    pub status: Option<TaxStatus>,

    /// The customer's VAT or tax identification number; an EU one is checked with VIES.
    pub vat_number: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerTaxInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            custom_rates: None,
            exemption_reason: None,
            legal_number: None,
            status: None,
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `custom_rates`.
    #[must_use]
    pub fn custom_rates(mut self, custom_rates: impl Into<Vec<CustomTaxRate>>) -> Self {
        self.custom_rates = Some(custom_rates.into());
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

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, status: impl Into<TaxStatus>) -> Self {
        self.status = Some(status.into());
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

impl crate::models::codec::Decode for CustomerTaxInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("custom_rates")?;
        let field_1 = fields.nullable("exemption_reason")?;
        let field_2 = fields.nullable("legal_number")?;
        let field_3 = fields.optional("status")?;
        let field_4 = fields.nullable("vat_number")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_rates: field_0,
            exemption_reason: field_1,
            legal_number: field_2,
            status: field_3,
            vat_number: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerTaxInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "custom_rates", &self.custom_rates)?;
        crate::models::codec::put_some(out, "exemption_reason", &self.exemption_reason)?;
        crate::models::codec::put_some(out, "legal_number", &self.legal_number)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerTaxInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerTaxInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
