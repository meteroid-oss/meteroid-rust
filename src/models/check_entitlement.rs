// this file is @generated
use super::resource_name::ResourceName;

/// What a check asks. `explain` and `current_count` take a secret key.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckEntitlement {
    /// Attributes of the resource, `{"site.environment": "staging"}`, for rows with a
    /// `condition`; a stored resource's own values win.
    pub attributes: Option<std::collections::HashMap<String, String>>,

    /// A limit counted by your app: the count to check, instead of the last one reported.
    pub current_count: Option<Option<rust_decimal::Decimal>>,

    /// Adds how each level's value was made (`explain` on each level).
    pub explain: Option<bool>,

    /// The feature, by code or id.
    pub feature: String,

    /// The units about to be used; 1 by default. `0` asks whether the customer is still within
    /// the limit: refused once usage is already past a limit that refuses, as a credit balance
    /// below 0 is.
    pub requested: Option<Option<rust_decimal::Decimal>>,

    /// The resource the use is for, stored or not: `{"id": "res_…"}`, or
    /// `{"type": "site", "key": "s1"}`. Left out: the customer as a whole.
    pub resource: Option<Option<ResourceName>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CheckEntitlement {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(feature: impl Into<String>) -> Self {
        Self {
            attributes: None,
            current_count: None,
            explain: None,
            feature: feature.into(),
            requested: None,
            resource: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `attributes`.
    #[must_use]
    pub fn attributes(
        mut self,
        attributes: impl Into<std::collections::HashMap<String, String>>,
    ) -> Self {
        self.attributes = Some(attributes.into());
        self
    }

    /// Sets `current_count`.
    #[must_use]
    pub fn current_count(mut self, current_count: impl Into<rust_decimal::Decimal>) -> Self {
        self.current_count = Some(Some(current_count.into()));
        self
    }

    /// Sends `current_count` as `null`, clearing it.
    #[must_use]
    pub fn clear_current_count(mut self) -> Self {
        self.current_count = Some(None);
        self
    }

    /// Sets `explain`.
    #[must_use]
    pub fn explain(mut self, explain: impl Into<bool>) -> Self {
        self.explain = Some(explain.into());
        self
    }

    /// Sets `requested`.
    #[must_use]
    pub fn requested(mut self, requested: impl Into<rust_decimal::Decimal>) -> Self {
        self.requested = Some(Some(requested.into()));
        self
    }

    /// Sends `requested` as `null`, clearing it.
    #[must_use]
    pub fn clear_requested(mut self) -> Self {
        self.requested = Some(None);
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

impl crate::models::codec::Decode for CheckEntitlement {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("attributes")?;
        let field_1 = fields.nullable("current_count")?;
        let field_2 = fields.optional("explain")?;
        let field_3 = fields.required("feature")?;
        let field_4 = fields.nullable("requested")?;
        let field_5 = fields.nullable("resource")?;
        let rest = fields.rest()?;
        Ok(Self {
            attributes: field_0,
            current_count: field_1,
            explain: field_2,
            feature: field_3,
            requested: field_4,
            resource: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CheckEntitlement {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "attributes", &self.attributes)?;
        crate::models::codec::put_some(out, "current_count", &self.current_count)?;
        crate::models::codec::put_some(out, "explain", &self.explain)?;
        out.put("feature", &self.feature)?;
        crate::models::codec::put_some(out, "requested", &self.requested)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CheckEntitlement {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CheckEntitlement {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
