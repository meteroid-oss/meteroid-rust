// this file is @generated
use super::resource_name::ResourceName;

/// A count your app reports for a limit it counts: `set` the count, or `add` to it (negative to
/// remove), for the customer or for one resource.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReportUsage {
    /// A change of the count.
    pub add: Option<Option<rust_decimal::Decimal>>,

    /// When the count was true; the time received by default.
    pub at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// The resource counted, stored or not: `{"id": …}`, or `{"type": …, "key": …}`. Left out:
    /// the customer as a whole.
    pub resource: Option<Option<ResourceName>>,

    /// The count now, not negative.
    pub set: Option<Option<rust_decimal::Decimal>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ReportUsage {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add: None,
            at: None,
            resource: None,
            set: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add`.
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, add: impl Into<rust_decimal::Decimal>) -> Self {
        self.add = Some(Some(add.into()));
        self
    }

    /// Sends `add` as `null`, clearing it.
    #[must_use]
    pub fn clear_add(mut self) -> Self {
        self.add = Some(None);
        self
    }

    /// Sets `at`.
    #[must_use]
    pub fn at(mut self, at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.at = Some(Some(at.into()));
        self
    }

    /// Sends `at` as `null`, clearing it.
    #[must_use]
    pub fn clear_at(mut self) -> Self {
        self.at = Some(None);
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

    /// Sets `set`.
    #[must_use]
    pub fn set(mut self, set: impl Into<rust_decimal::Decimal>) -> Self {
        self.set = Some(Some(set.into()));
        self
    }

    /// Sends `set` as `null`, clearing it.
    #[must_use]
    pub fn clear_set(mut self) -> Self {
        self.set = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ReportUsage {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("add")?;
        let field_1 = fields.nullable("at")?;
        let field_2 = fields.nullable("resource")?;
        let field_3 = fields.nullable("set")?;
        let rest = fields.rest()?;
        Ok(Self {
            add: field_0,
            at: field_1,
            resource: field_2,
            set: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ReportUsage {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add", &self.add)?;
        crate::models::codec::put_some(out, "at", &self.at)?;
        crate::models::codec::put_some(out, "resource", &self.resource)?;
        crate::models::codec::put_some(out, "set", &self.set)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ReportUsage {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ReportUsage {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
