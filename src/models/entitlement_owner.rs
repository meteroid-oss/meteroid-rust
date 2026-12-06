// this file is @generated
use super::owner_type::OwnerType;

/// What a row belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct EntitlementOwner {
    /// The owner's id, of its `type`'s prefix (`plan_…`, `cus_…`).
    pub id: String,

    /// The plan and version's, the add-on's or the customer's name, where known.
    pub name: Option<String>,

    /// What owns the row.
    pub r#type: OwnerType,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl EntitlementOwner {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(id: impl Into<String>, r#type: impl Into<OwnerType>) -> Self {
        Self {
            id: id.into(),
            name: None,
            r#type: r#type.into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

impl crate::models::codec::Decode for EntitlementOwner {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("id")?;
        let field_1 = fields.optional("name")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            id: field_0,
            name: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for EntitlementOwner {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for EntitlementOwner {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for EntitlementOwner {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
