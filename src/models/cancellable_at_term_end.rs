// this file is @generated

/// Cancelled only at the end of a term (a lock-in): an earlier cancellation is refused.
#[derive(Clone, Debug, PartialEq)]
pub struct CancellableAtTermEnd {
    /// `at_term_end`: names this variant of `TermCancellation`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellableAtTermEnd {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            r#type: "at_term_end".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellableAtTermEnd {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            r#type: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CancellableAtTermEnd {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellableAtTermEnd {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellableAtTermEnd {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `at_term_end`.
impl Default for CancellableAtTermEnd {
    fn default() -> Self {
        Self {
            r#type: "at_term_end".into(),
            extra: serde_json::Map::new(),
        }
    }
}
