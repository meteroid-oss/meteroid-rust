// this file is @generated

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PaginationResponse {
    pub page: i32,

    pub per_page: i32,

    pub total_items: i64,

    pub total_pages: i32,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PaginationResponse {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(page: i32, per_page: i32, total_items: i64, total_pages: i32) -> Self {
        Self {
            page,
            per_page,
            total_items,
            total_pages,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PaginationResponse {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("page")?;
        let field_1 = fields.required("per_page")?;
        let field_2 = fields.required("total_items")?;
        let field_3 = fields.required("total_pages")?;
        let rest = fields.rest()?;
        Ok(Self {
            page: field_0,
            per_page: field_1,
            total_items: field_2,
            total_pages: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PaginationResponse {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("page", &self.page)?;
        out.put("per_page", &self.per_page)?;
        out.put("total_items", &self.total_items)?;
        out.put("total_pages", &self.total_pages)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PaginationResponse {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PaginationResponse {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
