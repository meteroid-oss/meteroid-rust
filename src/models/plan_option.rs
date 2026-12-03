// this file is @generated
use super::plan_option_id::PlanOptionId;

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanOption {
    /// The option's handle in the API, kept across plan versions (e.g. `annual`).
    pub alias: String,

    /// Not on the pricing page or in the portal; still sold when named.
    pub hidden: bool,

    pub id: PlanOptionId,

    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanOption {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        alias: impl Into<String>,
        hidden: bool,
        id: impl Into<PlanOptionId>,
        name: impl Into<String>,
    ) -> Self {
        Self {
            alias: alias.into(),
            hidden,
            id: id.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanOption {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("alias")?;
        let field_1 = fields.required("hidden")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            hidden: field_1,
            id: field_2,
            name: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanOption {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("alias", &self.alias)?;
        out.put("hidden", &self.hidden)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanOption {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanOption {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
