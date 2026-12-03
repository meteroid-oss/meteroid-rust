// this file is @generated
use super::{payment_methods_config::PaymentMethodsConfig, usage_filter::UsageFilter};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubscriptionUpdateRequest {
    /// If false, invoices will stay in Draft until manually reviewed and finalized.
    pub auto_advance_invoices: Option<Option<bool>>,

    /// Automatically try to charge the customer's configured payment method on finalize.
    pub charge_automatically: Option<Option<bool>>,

    /// Partial update of custom property values (merge; send a key with `null` to remove it).
    /// Validated against the tenant's `SUBSCRIPTION` property definitions. Omit to leave unchanged.
    pub custom_properties: Option<serde_json::Value>,

    /// Default memo for invoices
    pub invoice_memo: Option<Option<String>>,

    /// Payment terms in days (0 = due on issue)
    pub net_terms: Option<Option<i32>>,

    /// Payment methods configuration (Online, BankTransfer, or External)
    pub payment_methods_config: Option<Option<PaymentMethodsConfig>>,

    /// Purchase order number
    pub purchase_order: Option<Option<String>>,

    /// Omit to leave the resource unchanged; `null` subscribes for the whole customer. Only
    /// before the subscription is active.
    pub resource_id: Option<Option<String>>,

    /// Deprecated, use `resource_id`: the resource as a filter, as on create; `null` for the
    /// whole customer. Only changed before the subscription is active.
    pub usage_filter: Option<Option<UsageFilter>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionUpdateRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            auto_advance_invoices: None,
            charge_automatically: None,
            custom_properties: None,
            invoice_memo: None,
            net_terms: None,
            payment_methods_config: None,
            purchase_order: None,
            resource_id: None,
            usage_filter: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `auto_advance_invoices`.
    #[must_use]
    pub fn auto_advance_invoices(mut self, auto_advance_invoices: impl Into<bool>) -> Self {
        self.auto_advance_invoices = Some(Some(auto_advance_invoices.into()));
        self
    }

    /// Sends `auto_advance_invoices` as `null`, clearing it.
    #[must_use]
    pub fn clear_auto_advance_invoices(mut self) -> Self {
        self.auto_advance_invoices = Some(None);
        self
    }

    /// Sets `charge_automatically`.
    #[must_use]
    pub fn charge_automatically(mut self, charge_automatically: impl Into<bool>) -> Self {
        self.charge_automatically = Some(Some(charge_automatically.into()));
        self
    }

    /// Sends `charge_automatically` as `null`, clearing it.
    #[must_use]
    pub fn clear_charge_automatically(mut self) -> Self {
        self.charge_automatically = Some(None);
        self
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(mut self, custom_properties: impl Into<serde_json::Value>) -> Self {
        self.custom_properties = Some(custom_properties.into());
        self
    }

    /// Sets `invoice_memo`.
    #[must_use]
    pub fn invoice_memo(mut self, invoice_memo: impl Into<String>) -> Self {
        self.invoice_memo = Some(Some(invoice_memo.into()));
        self
    }

    /// Sends `invoice_memo` as `null`, clearing it.
    #[must_use]
    pub fn clear_invoice_memo(mut self) -> Self {
        self.invoice_memo = Some(None);
        self
    }

    /// Sets `net_terms`.
    #[must_use]
    pub fn net_terms(mut self, net_terms: impl Into<i32>) -> Self {
        self.net_terms = Some(Some(net_terms.into()));
        self
    }

    /// Sends `net_terms` as `null`, clearing it.
    #[must_use]
    pub fn clear_net_terms(mut self) -> Self {
        self.net_terms = Some(None);
        self
    }

    /// Sets `payment_methods_config`.
    #[must_use]
    pub fn payment_methods_config(
        mut self,
        payment_methods_config: impl Into<PaymentMethodsConfig>,
    ) -> Self {
        self.payment_methods_config = Some(Some(payment_methods_config.into()));
        self
    }

    /// Sends `payment_methods_config` as `null`, clearing it.
    #[must_use]
    pub fn clear_payment_methods_config(mut self) -> Self {
        self.payment_methods_config = Some(None);
        self
    }

    /// Sets `purchase_order`.
    #[must_use]
    pub fn purchase_order(mut self, purchase_order: impl Into<String>) -> Self {
        self.purchase_order = Some(Some(purchase_order.into()));
        self
    }

    /// Sends `purchase_order` as `null`, clearing it.
    #[must_use]
    pub fn clear_purchase_order(mut self) -> Self {
        self.purchase_order = Some(None);
        self
    }

    /// Sets `resource_id`.
    #[must_use]
    pub fn resource_id(mut self, resource_id: impl Into<String>) -> Self {
        self.resource_id = Some(Some(resource_id.into()));
        self
    }

    /// Sends `resource_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_resource_id(mut self) -> Self {
        self.resource_id = Some(None);
        self
    }

    /// Sets `usage_filter`.
    #[must_use]
    pub fn usage_filter(mut self, usage_filter: impl Into<UsageFilter>) -> Self {
        self.usage_filter = Some(Some(usage_filter.into()));
        self
    }

    /// Sends `usage_filter` as `null`, clearing it.
    #[must_use]
    pub fn clear_usage_filter(mut self) -> Self {
        self.usage_filter = Some(None);
        self
    }
}

impl crate::models::codec::Decode for SubscriptionUpdateRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("auto_advance_invoices")?;
        let field_1 = fields.nullable("charge_automatically")?;
        let field_2 = fields.optional("custom_properties")?;
        let field_3 = fields.nullable("invoice_memo")?;
        let field_4 = fields.nullable("net_terms")?;
        let field_5 = fields.nullable("payment_methods_config")?;
        let field_6 = fields.nullable("purchase_order")?;
        let field_7 = fields.nullable("resource_id")?;
        let field_8 = fields.nullable("usage_filter")?;
        let rest = fields.rest()?;
        Ok(Self {
            auto_advance_invoices: field_0,
            charge_automatically: field_1,
            custom_properties: field_2,
            invoice_memo: field_3,
            net_terms: field_4,
            payment_methods_config: field_5,
            purchase_order: field_6,
            resource_id: field_7,
            usage_filter: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionUpdateRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "auto_advance_invoices", &self.auto_advance_invoices)?;
        crate::models::codec::put_some(out, "charge_automatically", &self.charge_automatically)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        crate::models::codec::put_some(out, "invoice_memo", &self.invoice_memo)?;
        crate::models::codec::put_some(out, "net_terms", &self.net_terms)?;
        crate::models::codec::put_some(
            out,
            "payment_methods_config",
            &self.payment_methods_config,
        )?;
        crate::models::codec::put_some(out, "purchase_order", &self.purchase_order)?;
        crate::models::codec::put_some(out, "resource_id", &self.resource_id)?;
        crate::models::codec::put_some(out, "usage_filter", &self.usage_filter)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionUpdateRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionUpdateRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
