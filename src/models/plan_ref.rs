// this file is @generated
use super::plan_id::PlanId;

/// A plan named by another resource: a subscription's and a checkout's at the version and the
/// option bought, a pricing card's as the plan alone.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanRef {
    /// The plan's code; its id when the code cannot be read.
    pub code: String,

    /// The plan's id.
    pub id: PlanId,

    /// The option, by alias; none for a subscription older than options, or the plan named
    /// alone.
    pub option: Option<String>,

    /// The version number; none where the plan is named alone (a pricing card).
    pub version: Option<i32>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, id: impl Into<PlanId>) -> Self {
        Self {
            code: code.into(),
            id: id.into(),
            option: None,
            version: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.optional("option")?;
        let field_3 = fields.optional("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            id: field_1,
            option: field_2,
            version: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
