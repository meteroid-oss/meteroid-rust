// this file is @generated
use super::offer_id::OfferId;

/// An offer named by another resource.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct OfferRef {
    /// The offer's code; its id when the code cannot be read.
    pub code: String,

    /// The offer's id.
    pub id: OfferId,

    /// The offer's name.
    pub name: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl OfferRef {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(code: impl Into<String>, id: impl Into<OfferId>, name: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            id: id.into(),
            name: name.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for OfferRef {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("code")?;
        let field_1 = fields.required("id")?;
        let field_2 = fields.required("name")?;
        let rest = fields.rest()?;
        Ok(Self {
            code: field_0,
            id: field_1,
            name: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for OfferRef {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("code", &self.code)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for OfferRef {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for OfferRef {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
