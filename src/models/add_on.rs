// this file is @generated
use super::{add_on_id::AddOnId, charge::Charge, entitlement::Entitlement};

/// A charge sold beside a plan: one product, priced per currency and cadence, the
/// subscription's cadence picking its price. A plan version offers it (`add_ons`), a
/// subscription holds it.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AddOn {
    /// No longer sold; the subscriptions holding it keep it.
    pub archived: bool,

    /// Its prices are each in every option (`*`).
    pub charge: Charge,

    /// Unique per tenant, immutable; paths and plan versions take it in place of the id.
    pub code: String,

    /// When the add-on was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What the add-on is, in the tenant's words.
    pub description: Option<String>,

    /// Its rows, canonical; each counts per instance held (seats held for one sold per seat).
    pub entitlements: Vec<Entitlement>,

    /// The add-on's id.
    pub id: AddOnId,

    /// How many a subscription may hold; none: no limit. One charging per seat is held once.
    pub max_instances: Option<i32>,

    /// What a buyer reads, on the portal, checkout and invoices.
    pub name: String,

    /// Customers may add it themselves (portal, checkout).
    pub self_serviceable: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        charge: Charge,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        entitlements: Vec<Entitlement>,
        id: impl Into<AddOnId>,
        name: impl Into<String>,
        self_serviceable: bool,
    ) -> Self {
        Self {
            archived,
            charge,
            code: code.into(),
            created_at,
            description: None,
            entitlements,
            id: id.into(),
            max_instances: None,
            name: name.into(),
            self_serviceable,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("archived")?;
        let field_1 = fields.required("charge")?;
        let field_2 = fields.required("code")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.required("entitlements")?;
        let field_6 = fields.required("id")?;
        let field_7 = fields.optional("max_instances")?;
        let field_8 = fields.required("name")?;
        let field_9 = fields.required("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            archived: field_0,
            charge: field_1,
            code: field_2,
            created_at: field_3,
            description: field_4,
            entitlements: field_5,
            id: field_6,
            max_instances: field_7,
            name: field_8,
            self_serviceable: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("archived", &self.archived)?;
        out.put("charge", &self.charge)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("entitlements", &self.entitlements)?;
        out.put("id", &self.id)?;
        crate::models::codec::put_some(out, "max_instances", &self.max_instances)?;
        out.put("name", &self.name)?;
        out.put("self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
