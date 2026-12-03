// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct IssueLicenseRequest {
    /// Customer ID or alias
    pub customer_id: String,

    /// Ephemeral, for CI and other short-lived installations: the activation code can be used
    /// by any number of installations, each gets one license of this many hours (1 to 24), never
    /// renewed. Not with `offline` or `validity_days`.
    pub ephemeral_hours: Option<Option<i32>>,

    /// Offline only. The installation's id as it reports it, up to 255 characters without
    /// spaces: the license names it (`aud`) and stays bound to it. Without one, the license is
    /// not tied to an installation.
    pub instance_id: Option<Option<String>>,

    /// Signed into the license as is, for the licensed software to read: at most 20 entries,
    /// keys of 1 to 64 characters among `a-z`, `0-9`, `_`, `.` and `-`, values up to 256
    /// characters. Reserved: `environment` only takes `non_production`.
    pub metadata: Option<std::collections::HashMap<String, String>>,

    /// Delivers the license at once as a signed offline license, for an installation that
    /// can't reach the license server: no activation code, no refresh. Default: false.
    pub offline: Option<bool>,

    /// Ties the license to this subscription of the customer: it is renewed while the
    /// subscription is paid, and carries its plan's entitlements.
    pub subscription_id: Option<Option<String>>,

    /// Online: lifetime of each license token the installation refreshes, 1 to 31 days.
    /// Default: 7. Offline: lifetime of the signed license, 1 to 400 days. Default: 365.
    pub validity_days: Option<Option<i32>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IssueLicenseRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(customer_id: impl Into<String>) -> Self {
        Self {
            customer_id: customer_id.into(),
            ephemeral_hours: None,
            instance_id: None,
            metadata: None,
            offline: None,
            subscription_id: None,
            validity_days: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `offline`.
    #[must_use]
    pub fn offline(mut self, offline: impl Into<bool>) -> Self {
        self.offline = Some(offline.into());
        self
    }

    /// Sets `subscription_id`.
    #[must_use]
    pub fn subscription_id(mut self, subscription_id: impl Into<String>) -> Self {
        self.subscription_id = Some(Some(subscription_id.into()));
        self
    }

    /// Sends `subscription_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_subscription_id(mut self) -> Self {
        self.subscription_id = Some(None);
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

impl crate::models::codec::Decode for IssueLicenseRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("customer_id")?;
        let field_1 = fields.nullable("ephemeral_hours")?;
        let field_2 = fields.nullable("instance_id")?;
        let field_3 = fields.optional("metadata")?;
        let field_4 = fields.optional("offline")?;
        let field_5 = fields.nullable("subscription_id")?;
        let field_6 = fields.nullable("validity_days")?;
        let rest = fields.rest()?;
        Ok(Self {
            customer_id: field_0,
            ephemeral_hours: field_1,
            instance_id: field_2,
            metadata: field_3,
            offline: field_4,
            subscription_id: field_5,
            validity_days: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IssueLicenseRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("customer_id", &self.customer_id)?;
        crate::models::codec::put_some(out, "ephemeral_hours", &self.ephemeral_hours)?;
        crate::models::codec::put_some(out, "instance_id", &self.instance_id)?;
        crate::models::codec::put_some(out, "metadata", &self.metadata)?;
        crate::models::codec::put_some(out, "offline", &self.offline)?;
        crate::models::codec::put_some(out, "subscription_id", &self.subscription_id)?;
        crate::models::codec::put_some(out, "validity_days", &self.validity_days)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IssueLicenseRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IssueLicenseRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
