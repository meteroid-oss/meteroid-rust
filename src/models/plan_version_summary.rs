// this file is @generated
use super::{currency::Currency, plan_version_id::PlanVersionId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanVersionSummary {
    pub created_at: chrono::DateTime<chrono::Utc>,

    pub currency: Currency,

    pub id: PlanVersionId,

    pub is_draft: bool,

    pub version: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanVersionSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<Currency>,
        id: impl Into<PlanVersionId>,
        is_draft: bool,
        version: i32,
    ) -> Self {
        Self {
            created_at,
            currency: currency.into(),
            id: id.into(),
            is_draft,
            version,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanVersionSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("id")?;
        let field_3 = fields.required("is_draft")?;
        let field_4 = fields.required("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            currency: field_1,
            id: field_2,
            is_draft: field_3,
            version: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PlanVersionSummary {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("created_at", &self.created_at)?;
        out.put("currency", &self.currency)?;
        out.put("id", &self.id)?;
        out.put("is_draft", &self.is_draft)?;
        out.put("version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PlanVersionSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PlanVersionSummary {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
