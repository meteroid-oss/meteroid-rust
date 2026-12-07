// this file is @generated
use super::{
    entitlement_input::EntitlementInput, invoicing_patch::InvoicingPatch,
    payment_methods::PaymentMethods, resource_name::ResourceName,
};

/// A merge patch: a field left out is unchanged, `null` clears it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateSubscription {
    /// Merged into the subscription's, validated against the tenant's custom property
    /// definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The day it stops renewing and completes; `null`: it renews until cancelled. Only what is
    /// not billed yet moves: a date after today that cuts no period already billed (a date inside
    /// one is a cancellation on that date: `POST …/cancel`). Refused while a cancellation is
    /// scheduled, or a change on or after the date.
    pub end_date: Option<Option<chrono::NaiveDate>>,

    /// The subscription's own entitlement rows, written whole (`set` only): a row read back the
    /// same keeps its id and history, one changed gets a successor, one left out is revoked.
    /// `[]` revokes them all.
    pub entitlement_overrides: Option<Option<Vec<EntitlementInput>>>,

    /// The integrator's own id, unique per tenant; `null` clears it.
    pub external_id: Option<Option<String>>,

    /// Its invoicing terms from now on, merged field by field.
    pub invoicing: Option<Option<InvoicingPatch>>,

    /// How its invoices are paid from now on, replaced whole; `null`: as its invoicing entity
    /// offers.
    pub payment_methods: Option<Option<PaymentMethods>>,

    /// A stored resource of the customer to subscribe for, `{"id": …}` or
    /// `{"type": …, "key": …}`; `null`: the whole customer. Only before the subscription is active.
    pub resource: Option<Option<ResourceName>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateSubscription {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            custom_properties: None,
            end_date: None,
            entitlement_overrides: None,
            external_id: None,
            invoicing: None,
            payment_methods: None,
            resource: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `end_date`.
    #[must_use]
    pub fn end_date(mut self, end_date: impl Into<chrono::NaiveDate>) -> Self {
        self.end_date = Some(Some(end_date.into()));
        self
    }

    /// Sends `end_date` as `null`, clearing it.
    #[must_use]
    pub fn clear_end_date(mut self) -> Self {
        self.end_date = Some(None);
        self
    }

    /// Sets `entitlement_overrides`.
    #[must_use]
    pub fn entitlement_overrides(
        mut self,
        entitlement_overrides: impl Into<Vec<EntitlementInput>>,
    ) -> Self {
        self.entitlement_overrides = Some(Some(entitlement_overrides.into()));
        self
    }

    /// Sends `entitlement_overrides` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlement_overrides(mut self) -> Self {
        self.entitlement_overrides = Some(None);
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

    /// Sets `invoicing`.
    #[must_use]
    pub fn invoicing(mut self, invoicing: impl Into<InvoicingPatch>) -> Self {
        self.invoicing = Some(Some(invoicing.into()));
        self
    }

    /// Sends `invoicing` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoicing(mut self) -> Self {
        self.invoicing = Some(None);
        self
    }

    /// Sets `payment_methods`.
    #[must_use]
    pub fn payment_methods(mut self, payment_methods: impl Into<PaymentMethods>) -> Self {
        self.payment_methods = Some(Some(payment_methods.into()));
        self
    }

    /// Sends `payment_methods` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_methods(mut self) -> Self {
        self.payment_methods = Some(None);
        self
    }

    /// Sets `resource`.
    #[must_use]
    pub fn resource(mut self, resource: impl Into<ResourceName>) -> Self {
        self.resource = Some(Some(resource.into()));
        self
    }

    /// Sends `resource` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource(mut self) -> Self {
        self.resource = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateSubscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("custom_properties")?;
        let field_1 = fields.nullable("end_date")?;
        let field_2 = fields.nullable("entitlement_overrides")?;
        let field_3 = fields.nullable("external_id")?;
        let field_4 = fields.nullable("invoicing")?;
        let field_5 = fields.nullable("payment_methods")?;
        let field_6 = fields.nullable("resource")?;
        let rest = fields.rest()?;
        Ok(Self {
            custom_properties: field_0,
            end_date: field_1,
            entitlement_overrides: field_2,
            external_id: field_3,
            invoicing: field_4,
            payment_methods: field_5,
            resource: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateSubscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "end_date", &self.end_date)?;
        crate::models::codec::put_some(out, "entitlement_overrides", &self.entitlement_overrides)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        crate::models::codec::put_some(out, "invoicing", &self.invoicing)?;
        crate::models::codec::put_some(out, "payment_methods", &self.payment_methods)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateSubscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateSubscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
