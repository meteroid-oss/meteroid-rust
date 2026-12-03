// this file is @generated

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PatchPlanRequest {
    pub description: Option<Option<String>>,

    pub name: Option<Option<String>>,

    pub self_service_rank: Option<Option<i32>>,

    /// "Sold for": the resource type its subscriptions are for, `null` for the customer.
    pub sold_for_resource_type_id: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PatchPlanRequest {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            name: None,
            self_service_rank: None,
            sold_for_resource_type_id: None,
            extra: serde_json::Map::new(),
        }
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

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `self_service_rank`.
    #[must_use]
    pub fn self_service_rank(mut self, self_service_rank: impl Into<i32>) -> Self {
        self.self_service_rank = Some(Some(self_service_rank.into()));
        self
    }

    /// Sends `self_service_rank` as `null`, clearing it.
    #[must_use]
    pub fn clear_self_service_rank(mut self) -> Self {
        self.self_service_rank = Some(None);
        self
    }

    /// Sets `sold_for_resource_type_id`.
    #[must_use]
    pub fn sold_for_resource_type_id(
        mut self,
        sold_for_resource_type_id: impl Into<String>,
    ) -> Self {
        self.sold_for_resource_type_id = Some(Some(sold_for_resource_type_id.into()));
        self
    }

    /// Sends `sold_for_resource_type_id` as `null`, clearing it.
    #[must_use]
    pub fn clear_sold_for_resource_type_id(mut self) -> Self {
        self.sold_for_resource_type_id = Some(None);
        self
    }
}

impl crate::models::codec::Decode for PatchPlanRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("name")?;
        let field_2 = fields.nullable("self_service_rank")?;
        let field_3 = fields.nullable("sold_for_resource_type_id")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            name: field_1,
            self_service_rank: field_2,
            sold_for_resource_type_id: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PatchPlanRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "self_service_rank", &self.self_service_rank)?;
        crate::models::codec::put_some(
            out,
            "sold_for_resource_type_id",
            &self.sold_for_resource_type_id,
        )?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PatchPlanRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PatchPlanRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
