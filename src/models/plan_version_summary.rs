// this file is @generated
use super::version_status::VersionStatus;

/// A version of a plan as listed, without its charges: read it whole with
/// `GET /plans/{id_or_code}?version=<number>`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PlanVersionSummary {
    /// When the version was first written, as a draft.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The version's default currency (ISO 4217). Unused for a plan that bills nothing (free,
    /// or nothing priced): it is sold in every currency.
    pub currency: String,

    /// 1 for the first version, counting up.
    pub number: i32,

    /// Draft, active or superseded.
    pub status: VersionStatus,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PlanVersionSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        number: i32,
        status: impl Into<VersionStatus>,
    ) -> Self {
        Self {
            created_at,
            currency: currency.into(),
            number,
            status: status.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PlanVersionSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("created_at")?;
        let field_1 = fields.required("currency")?;
        let field_2 = fields.required("number")?;
        let field_3 = fields.required("status")?;
        let rest = fields.rest()?;
        Ok(Self {
            created_at: field_0,
            currency: field_1,
            number: field_2,
            status: field_3,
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
        out.put("number", &self.number)?;
        out.put("status", &self.status)?;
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
