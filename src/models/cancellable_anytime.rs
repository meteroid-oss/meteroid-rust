// this file is @generated

/// Cancelled at any time, the unused part of the period paid in advance given back.
#[derive(Clone, Debug, PartialEq)]
pub struct CancellableAnytime {
    /// `anytime`: names this variant of `TermCancellation`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CancellableAnytime {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            r#type: "anytime".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CancellableAnytime {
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

impl crate::models::codec::Encode for CancellableAnytime {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CancellableAnytime {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CancellableAnytime {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}

/// Sets `type` to `anytime`.
impl Default for CancellableAnytime {
    fn default() -> Self {
        Self {
            r#type: "anytime".into(),
            extra: serde_json::Map::new(),
        }
    }
}
