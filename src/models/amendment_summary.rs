// this file is @generated

/// The names of what a scheduled amendment adds and removes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AmendmentSummary {
    /// The names of the add-ons it adds.
    pub added_add_ons: Vec<String>,

    /// The names of the charges it adds.
    pub added_charges: Vec<String>,

    /// The names of the add-ons it removes.
    pub removed_add_ons: Vec<String>,

    /// The names of the charges it removes.
    pub removed_charges: Vec<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AmendmentSummary {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        added_add_ons: Vec<String>,
        added_charges: Vec<String>,
        removed_add_ons: Vec<String>,
        removed_charges: Vec<String>,
    ) -> Self {
        Self {
            added_add_ons,
            added_charges,
            removed_add_ons,
            removed_charges,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AmendmentSummary {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("added_add_ons")?;
        let field_1 = fields.required("added_charges")?;
        let field_2 = fields.required("removed_add_ons")?;
        let field_3 = fields.required("removed_charges")?;
        let rest = fields.rest()?;
        Ok(Self {
            added_add_ons: field_0,
            added_charges: field_1,
            removed_add_ons: field_2,
            removed_charges: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AmendmentSummary {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("added_add_ons", &self.added_add_ons)?;
        out.put("added_charges", &self.added_charges)?;
        out.put("removed_add_ons", &self.removed_add_ons)?;
        out.put("removed_charges", &self.removed_charges)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AmendmentSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AmendmentSummary {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
