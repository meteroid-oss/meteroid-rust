// this file is @generated
use super::add_on_ref::AddOnRef;

/// An add-on asked for, or a trial of it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RequestedAddOn {
    pub add_on: AddOnRef,

    pub id: String,

    pub trial_days: Option<i32>,

    /// `add_on`: names this variant of `FeatureRequestItem`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RequestedAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_on: AddOnRef, id: impl Into<String>) -> Self {
        Self {
            add_on,
            id: id.into(),
            trial_days: None,
            r#type: "add_on".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RequestedAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_on")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.optional("trial_days")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_on: field_0,
            id: field_1,
            trial_days: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RequestedAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_on", &self.add_on)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "trial_days", &self.trial_days)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RequestedAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RequestedAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
