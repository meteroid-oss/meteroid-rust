// this file is @generated
use super::electronic_address::ElectronicAddress;

/// How the customer's invoices are issued and sent, as written; every field may be left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomerInvoicingInput {
    /// The reference the customer routes invoices by (a Leitweg-ID), BT-10 of an e-invoice.
    pub buyer_reference: Option<Option<String>>,

    /// Where the customer receives e-invoices (BT-49).
    pub electronic_address: Option<Option<ElectronicAddress>>,

    /// Where invoices are sent, beside `email`; blank ones are dropped.
    pub emails: Option<Vec<String>>,

    /// The invoicing entity, by id (`GET /api/v2/invoicing-entities`); the tenant's default when
    /// left out.
    pub entity: Option<Option<String>>,

    /// BCP 47 tags, most preferred first; one at least must be a language invoices are rendered
    /// in.
    pub preferred_locales: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerInvoicingInput {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            buyer_reference: None,
            electronic_address: None,
            emails: None,
            entity: None,
            preferred_locales: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `emails`.
    #[must_use]
    pub fn emails(mut self, emails: impl Into<Vec<String>>) -> Self {
        self.emails = Some(emails.into());
        self
    }

    /// Sets `entity`.
    #[must_use]
    pub fn entity(mut self, entity: impl Into<String>) -> Self {
        self.entity = Some(Some(entity.into()));
        self
    }

    /// Sends `entity` as `null`, clearing it.
    #[must_use]
    pub fn clear_entity(mut self) -> Self {
        self.entity = Some(None);
        self
    }

    /// Sets `preferred_locales`.
    #[must_use]
    pub fn preferred_locales(mut self, preferred_locales: impl Into<Vec<String>>) -> Self {
        self.preferred_locales = Some(preferred_locales.into());
        self
    }
}

impl crate::models::codec::Decode for CustomerInvoicingInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("buyer_reference")?;
        let field_1 = fields.nullable("electronic_address")?;
        let field_2 = fields.optional("emails")?;
        let field_3 = fields.nullable("entity")?;
        let field_4 = fields.optional("preferred_locales")?;
        let rest = fields.rest()?;
        Ok(Self {
            buyer_reference: field_0,
            electronic_address: field_1,
            emails: field_2,
            entity: field_3,
            preferred_locales: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerInvoicingInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "buyer_reference", &self.buyer_reference)?;
        crate::models::codec::put_some(out, "electronic_address", &self.electronic_address)?;
        crate::models::codec::put_some(out, "emails", &self.emails)?;
        crate::models::codec::put_some(out, "entity", &self.entity)?;
        crate::models::codec::put_some(out, "preferred_locales", &self.preferred_locales)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerInvoicingInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerInvoicingInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
