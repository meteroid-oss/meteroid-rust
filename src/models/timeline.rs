// this file is @generated
use super::{
    dated_add_on::DatedAddOn, dated_discount::DatedDiscount, phase::Phase,
    projection_out::ProjectionOut, term::Term,
};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Timeline {
    pub add_ons: Vec<DatedAddOn>,

    pub discounts: Vec<DatedDiscount>,

    /// In order; a creation's phase at offset 0 included, from the billing start.
    pub phases: Vec<Phase>,

    pub projection: ProjectionOut,

    pub term: Option<Term>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Timeline {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        add_ons: Vec<DatedAddOn>,
        discounts: Vec<DatedDiscount>,
        phases: Vec<Phase>,
        projection: ProjectionOut,
    ) -> Self {
        Self {
            add_ons,
            discounts,
            phases,
            projection,
            term: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for Timeline {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("discounts")?;
        let field_2 = fields.required("phases")?;
        let field_3 = fields.required("projection")?;
        let field_4 = fields.optional("term")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            discounts: field_1,
            phases: field_2,
            projection: field_3,
            term: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for Timeline {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("discounts", &self.discounts)?;
        out.put("phases", &self.phases)?;
        out.put("projection", &self.projection)?;
        out.put("term", &self.term)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for Timeline {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for Timeline {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
