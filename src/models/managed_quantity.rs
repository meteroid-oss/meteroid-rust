// this file is @generated
use super::{
    managed_quantity_id::ManagedQuantityId, on_decrease::OnDecrease, on_increase::OnIncrease,
};

/// A count a subscription holds and changes over time (seats, licences), shared by every charge
/// naming it: a seat change changes it once for all of them.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct ManagedQuantity {
    /// Takes no new charge; the subscriptions holding it keep counting and changing it.
    pub archived: bool,

    /// Unique per tenant, immutable; charges and seat changes name it by it.
    pub code: String,

    /// When the quantity was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// The managed quantity's id.
    pub id: ManagedQuantityId,

    /// What a buyer reads ("Seats").
    pub name: String,

    /// When a decrease takes effect, for every subscription counting it.
    pub on_decrease: OnDecrease,

    /// When an increase takes effect, for every subscription counting it.
    pub on_increase: OnIncrease,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ManagedQuantity {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        id: impl Into<ManagedQuantityId>,
        name: impl Into<String>,
        on_decrease: impl Into<OnDecrease>,
        on_increase: impl Into<OnIncrease>,
    ) -> Self {
        Self {
            archived,
            code: code.into(),
            created_at,
            id: id.into(),
            name: name.into(),
            on_decrease: on_decrease.into(),
            on_increase: on_increase.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ManagedQuantity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("created_at")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.required("on_decrease")?;
        let field_6 = fields.required("on_increase")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            code: field_1,
            created_at: field_2,
            id: field_3,
            name: field_4,
            on_decrease: field_5,
            on_increase: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ManagedQuantity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("on_decrease", &self.on_decrease)?;
        out.put("on_increase", &self.on_increase)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ManagedQuantity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ManagedQuantity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
