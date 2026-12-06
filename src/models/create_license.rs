// this file is @generated
use super::license_delivery::LicenseDelivery;

/// A license to issue to a customer.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateLicense {
    /// The customer, by id or external id.
    pub customer: Option<Option<String>>,

    /// `online` when left out.
    pub delivery: Option<Option<LicenseDelivery>>,

    /// Ephemeral only, and required: each activation's lifetime, 1 to 24 hours.
    pub ephemeral_hours: Option<Option<i32>>,

    /// Offline only: the installation's id as it reports it, up to 255 characters without
    /// spaces. The license names it and stays bound to it; without one it is bound to none.
    pub instance_id: Option<Option<String>>,

    /// Signed into the license as is, for the licensed software to read: at most 20 entries,
    /// keys of 1 to 64 characters among `a-z`, `0-9`, `_`, `.` and `-`, values up to 256
    /// characters. Reserved: `environment` only takes `non_production`.
    pub metadata: Option<std::collections::HashMap<String, String>>,

    /// One of the customer's subscriptions, by id or external id: the license is renewed while
    /// it is paid and carries its plan's entitlements. It must entitle the customer (active or
    /// in trial).
    pub subscription: Option<Option<String>>,

    /// Online: each token's lifetime, 1 to 31 days, 7 by default. Offline: the license's, 1 to
    /// 400 days, 365 by default. Not for an ephemeral license.
    pub validity_days: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateLicense {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            customer: None,
            delivery: None,
            ephemeral_hours: None,
            instance_id: None,
            metadata: None,
            subscription: None,
            validity_days: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `customer`.
    #[must_use]
    pub fn customer(mut self, customer: impl Into<String>) -> Self {
        self.customer = Some(Some(customer.into()));
        self
    }

    /// Sends `customer` as `null`, clearing it.
    #[must_use]
    pub fn clear_customer(mut self) -> Self {
        self.customer = Some(None);
        self
    }

    /// Sets `delivery`.
    #[must_use]
    pub fn delivery(mut self, delivery: impl Into<LicenseDelivery>) -> Self {
        self.delivery = Some(Some(delivery.into()));
        self
    }

    /// Sends `delivery` as `null`, clearing it.
    #[must_use]
    pub fn clear_delivery(mut self) -> Self {
        self.delivery = Some(None);
        self
    }

    /// Sets `ephemeral_hours`.
    #[must_use]
    pub fn ephemeral_hours(mut self, ephemeral_hours: impl Into<i32>) -> Self {
        self.ephemeral_hours = Some(Some(ephemeral_hours.into()));
        self
    }

    /// Sends `ephemeral_hours` as `null`, clearing it.
    #[must_use]
    pub fn clear_ephemeral_hours(mut self) -> Self {
        self.ephemeral_hours = Some(None);
        self
    }

    /// Sets `instance_id`.
    #[must_use]
    pub fn instance_id(mut self, instance_id: impl Into<String>) -> Self {
        self.instance_id = Some(Some(instance_id.into()));
        self
    }

    /// Sends `instance_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_instance_id(mut self) -> Self {
        self.instance_id = Some(None);
        self
    }

    /// Sets `metadata`.
    #[must_use]
    pub fn metadata(
        mut self,
        metadata: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.metadata = Some(metadata.into());
        self
    }

    /// Sets `subscription`.
    #[must_use]
    pub fn subscription(mut self, subscription: impl Into<String>) -> Self {
        self.subscription = Some(Some(subscription.into()));
        self
    }

    /// Sends `subscription` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription(mut self) -> Self {
        self.subscription = Some(None);
        self
    }

    /// Sets `validity_days`.
    #[must_use]
    pub fn validity_days(mut self, validity_days: impl Into<i32>) -> Self {
        self.validity_days = Some(Some(validity_days.into()));
        self
    }

    /// Sends `validity_days` as `null`, clearing it.
    #[must_use]
    pub fn clear_validity_days(mut self) -> Self {
        self.validity_days = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CreateLicense {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("customer")?;
        let field_1 = fields.nullable("delivery")?;
        let field_2 = fields.nullable("ephemeral_hours")?;
        let field_3 = fields.nullable("instance_id")?;
        let field_4 = fields.optional("metadata")?;
        let field_5 = fields.nullable("subscription")?;
        let field_6 = fields.nullable("validity_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer: field_0,
            delivery: field_1,
            ephemeral_hours: field_2,
            instance_id: field_3,
            metadata: field_4,
            subscription: field_5,
            validity_days: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateLicense {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "customer", &self.customer)?;
        crate::models::codec::put_some(out, "delivery", &self.delivery)?;
        crate::models::codec::put_some(out, "ephemeral_hours", &self.ephemeral_hours)?;
        crate::models::codec::put_some(out, "instance_id", &self.instance_id)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "subscription", &self.subscription)?;
        crate::models::codec::put_some(out, "validity_days", &self.validity_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateLicense {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateLicense {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
