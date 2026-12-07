// this file is @generated
use super::{plan_draft::PlanDraft, plan_type::PlanType};

/// A plan to create, with its first version as a draft.
#[derive(Clone, Debug, PartialEq)]
pub struct CreatePlan {
    /// Unique per tenant, immutable; the name's slug when left out.
    pub code: Option<Option<String>>,

    /// 4,096 characters at most.
    pub description: Option<Option<String>>,

    /// The first version, a draft.
    pub draft: PlanDraft,

    /// The product family, by code or id; the default family when left out.
    pub family: Option<Option<String>>,

    /// 1 to 255 characters.
    pub name: String,

    /// The resource type its subscriptions are for, by code or id; none: the customer.
    pub sold_for: Option<Option<String>>,

    /// `standard` when left out.
    pub r#type: Option<PlanType>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreatePlan {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(draft: PlanDraft, name: impl Into<String>) -> Self {
        Self {
            code: None,
            description: None,
            draft,
            family: None,
            name: name.into(),
            sold_for: None,
            r#type: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `family`.
    #[must_use]
    pub fn family(mut self, family: impl Into<String>) -> Self {
        self.family = Some(Some(family.into()));
        self
    }

    /// Sends `family` as `null`, clearing it.
    #[must_use]
    pub fn clear_family(mut self) -> Self {
        self.family = Some(None);
        self
    }

    /// Sets `sold_for`.
    #[must_use]
    pub fn sold_for(mut self, sold_for: impl Into<String>) -> Self {
        self.sold_for = Some(Some(sold_for.into()));
        self
    }

    /// Sends `sold_for` as `null`, clearing it.
    #[must_use]
    pub fn clear_sold_for(mut self) -> Self {
        self.sold_for = Some(None);
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<PlanType>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }
}

impl crate::models::codec::Decode for CreatePlan {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("code")?;
        let field_1 = fields.nullable("description")?;
        let field_2 = fields.required("draft")?;
        let field_3 = fields.nullable("family")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.nullable("sold_for")?;
        let field_6 = fields.optional("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            description: field_1,
            draft: field_2,
            family: field_3,
            name: field_4,
            sold_for: field_5,
            r#type: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreatePlan {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        out.put("draft", &self.draft)?;
        crate::models::codec::put_some(out, "family", &self.family)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "sold_for", &self.sold_for)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreatePlan {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreatePlan {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
