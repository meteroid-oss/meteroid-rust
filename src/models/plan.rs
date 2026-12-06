// this file is @generated
use super::{
    listing::Listing, plan_id::PlanId, plan_offer::PlanOffer, plan_status::PlanStatus,
    plan_type::PlanType, plan_version::PlanVersion, product_family_ref::ProductFamilyRef,
    resource_type_ref::ResourceTypeRef,
};

/// A plan: a price sheet sold in versions. Its live fields (name, description, listing) change
/// in place; what it bills is in its versions, written through a draft and published.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Plan {
    /// The number of the version new subscriptions get.
    pub active_version: Option<i32>,

    /// `status` is `archived`, as every archivable resource says it.
    pub archived: bool,

    /// Unique per tenant, immutable; paths take it in place of the id.
    pub code: String,

    /// When the plan was created.
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// What the plan is, in the tenant's words.
    pub description: Option<String>,

    /// The product family it is sold in.
    pub family: ProductFamilyRef,

    /// A draft is being written: read it with `?version=draft`.
    pub has_draft: bool,

    /// The plan's id, `plan_…`.
    pub id: PlanId,

    /// How it reads on its family's pricing page and self-serve ladder.
    pub listing: Listing,

    /// What a buyer reads, on the pricing page, the portal and invoices.
    pub name: String,

    /// Its start offer, the same on every version: a trial, grants or both; absent when it has
    /// none.
    pub offer: Option<PlanOffer>,

    /// The resource type its subscriptions are for; none: the customer.
    pub sold_for: Option<ResourceTypeRef>,

    /// Draft, active, inactive or archived.
    pub status: PlanStatus,

    /// Standard, free or custom.
    pub r#type: PlanType,

    /// The version asked (`?version=`); left out of lists.
    pub version: Option<PlanVersion>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Plan {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        archived: bool,
        code: impl Into<String>,
        created_at: chrono::DateTime<chrono::Utc>,
        family: ProductFamilyRef,
        has_draft: bool,
        id: impl Into<PlanId>,
        listing: Listing,
        name: impl Into<String>,
        status: impl Into<PlanStatus>,
        r#type: impl Into<PlanType>,
    ) -> Self {
        Self {
            active_version: None,
            archived,
            code: code.into(),
            created_at,
            description: None,
            family,
            has_draft,
            id: id.into(),
            listing,
            name: name.into(),
            offer: None,
            sold_for: None,
            status: status.into(),
            r#type: r#type.into(),
            version: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Plan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("active_version")?;
        let field_1 = fields.required("archived")?;
        let field_2 = fields.required("code")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.optional("description")?;
        let field_5 = fields.required("family")?;
        let field_6 = fields.required("has_draft")?;
        let field_7 = fields.required("id")?;
        let field_8 = fields.required("listing")?;
        let field_9 = fields.required("name")?;
        let field_10 = fields.optional("offer")?;
        let field_11 = fields.optional("sold_for")?;
        let field_12 = fields.required("status")?;
        let field_13 = fields.required("type")?;
        let field_14 = fields.optional("version")?;
        let rest = fields.rest()?;
        Ok(Self {
            active_version: field_0,
            archived: field_1,
            code: field_2,
            created_at: field_3,
            description: field_4,
            family: field_5,
            has_draft: field_6,
            id: field_7,
            listing: field_8,
            name: field_9,
            offer: field_10,
            sold_for: field_11,
            status: field_12,
            r#type: field_13,
            version: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Plan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "active_version", &self.active_version)?;
        out.put("archived", &self.archived)?;
        out.put("code", &self.code)?;
        out.put("created_at", &self.created_at)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("family", &self.family)?;
        out.put("has_draft", &self.has_draft)?;
        out.put("id", &self.id)?;
        out.put("listing", &self.listing)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "offer", &self.offer)?;
        crate::models::codec::put_some(out, "sold_for", &self.sold_for)?;
        out.put("status", &self.status)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::put_some(out, "version", &self.version)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Plan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Plan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
