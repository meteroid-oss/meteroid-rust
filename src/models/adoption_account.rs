// this file is @generated
use super::{customer_id::CustomerId, money::Money, named_ref::NamedRef};

/// One customer on its way to its first payment.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AdoptionAccount {
    pub activated_at: Option<String>,

    /// 12 × MRR in the reporting currency; absent without an exchange rate.
    pub arr: Option<Money>,

    pub campaign: Option<String>,

    /// When the customer was created: the start of its activation.
    pub created_at: String,

    pub customer: CustomerId,

    /// Since the stall, else since the last step.
    pub days_stuck: i32,

    pub external_id: Option<String>,

    pub first_paid_at: Option<String>,

    /// `self_serve`, `sales` or `partner`; when none is recorded, inferred from a partner, then a
    /// quote or a creation in the dashboard, then a creation by a checkout; else `unknown`.
    pub motion: String,

    /// Contracted MRR of its live subscriptions, in its own currency.
    pub mrr: Money,

    pub name: String,

    pub next_step: Option<String>,

    pub owner: Option<NamedRef>,

    pub partner: Option<String>,

    /// The plan of its current subscription.
    pub plan: Option<NamedRef>,

    pub source: Option<String>,

    pub stage: Option<String>,

    pub stall_reason: Option<String>,

    pub status: String,

    /// Finalized invoices not yet paid, in its own currency.
    pub unpaid: Money,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AdoptionAccount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        created_at: impl Into<String>,
        customer: impl Into<CustomerId>,
        days_stuck: i32,
        motion: impl Into<String>,
        mrr: Money,
        name: impl Into<String>,
        status: impl Into<String>,
        unpaid: Money,
    ) -> Self {
        Self {
            activated_at: None,
            arr: None,
            campaign: None,
            created_at: created_at.into(),
            customer: customer.into(),
            days_stuck,
            external_id: None,
            first_paid_at: None,
            motion: motion.into(),
            mrr,
            name: name.into(),
            next_step: None,
            owner: None,
            partner: None,
            plan: None,
            source: None,
            stage: None,
            stall_reason: None,
            status: status.into(),
            unpaid,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AdoptionAccount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activated_at")?;
        let field_1 = fields.optional("arr")?;
        let field_2 = fields.optional("campaign")?;
        let field_3 = fields.required("created_at")?;
        let field_4 = fields.required("customer")?;
        let field_5 = fields.required("days_stuck")?;
        let field_6 = fields.optional("external_id")?;
        let field_7 = fields.optional("first_paid_at")?;
        let field_8 = fields.required("motion")?;
        let field_9 = fields.required("mrr")?;
        let field_10 = fields.required("name")?;
        let field_11 = fields.optional("next_step")?;
        let field_12 = fields.optional("owner")?;
        let field_13 = fields.optional("partner")?;
        let field_14 = fields.optional("plan")?;
        let field_15 = fields.optional("source")?;
        let field_16 = fields.optional("stage")?;
        let field_17 = fields.optional("stall_reason")?;
        let field_18 = fields.required("status")?;
        let field_19 = fields.required("unpaid")?;
        let rest = fields.rest()?;
        Ok(Self {
            activated_at: field_0,
            arr: field_1,
            campaign: field_2,
            created_at: field_3,
            customer: field_4,
            days_stuck: field_5,
            external_id: field_6,
            first_paid_at: field_7,
            motion: field_8,
            mrr: field_9,
            name: field_10,
            next_step: field_11,
            owner: field_12,
            partner: field_13,
            plan: field_14,
            source: field_15,
            stage: field_16,
            stall_reason: field_17,
            status: field_18,
            unpaid: field_19,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AdoptionAccount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activated_at", &self.activated_at)?;
        crate::models::codec::put_some(out, "arr", &self.arr)?;
        crate::models::codec::put_some(out, "campaign", &self.campaign)?;
        out.put("created_at", &self.created_at)?;
        out.put("customer", &self.customer)?;
        out.put("days_stuck", &self.days_stuck)?;
        crate::models::codec::put_some(out, "external_id", &self.external_id)?;
        crate::models::codec::put_some(out, "first_paid_at", &self.first_paid_at)?;
        out.put("motion", &self.motion)?;
        out.put("mrr", &self.mrr)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "next_step", &self.next_step)?;
        crate::models::codec::put_some(out, "owner", &self.owner)?;
        crate::models::codec::put_some(out, "partner", &self.partner)?;
        crate::models::codec::put_some(out, "plan", &self.plan)?;
        crate::models::codec::put_some(out, "source", &self.source)?;
        crate::models::codec::put_some(out, "stage", &self.stage)?;
        crate::models::codec::put_some(out, "stall_reason", &self.stall_reason)?;
        out.put("status", &self.status)?;
        out.put("unpaid", &self.unpaid)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AdoptionAccount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AdoptionAccount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
