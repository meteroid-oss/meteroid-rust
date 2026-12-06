// this file is @generated
use super::when::When;

/// A move of a usage-levels charge to another of its levels.
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeLevel {
    /// The usage the level includes, one of the charge's levels.
    pub included: rust_decimal::Decimal,

    /// A higher level applies `immediate`, a lower one at `period_end`; checked when sent, and
    /// as the direction says when left out.
    pub when: Option<Option<When>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangeLevel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(included: rust_decimal::Decimal) -> Self {
        Self {
            included,
            when: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `when`.
    #[must_use]
    pub fn when(mut self, when: impl Into<When>) -> Self {
        self.when = Some(Some(when.into()));
        self
    }

    /// Sends `when` as `null`, clearing it.
    #[must_use]
    pub fn clear_when(mut self) -> Self {
        self.when = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ChangeLevel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("included")?;
        let field_1 = fields.nullable("when")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            when: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangeLevel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("included", &self.included)?;
        crate::models::codec::put_some(out, "when", &self.when)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangeLevel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangeLevel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
