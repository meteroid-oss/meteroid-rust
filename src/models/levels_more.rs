// this file is @generated

/// Where the levels lead past their largest: sales.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct LevelsMore {
    /// Where to contact sales.
    pub contact_url: Option<String>,

    /// The sales-led plan of the ladder it leads to; none when it is the card's own.
    pub plan_name: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl LevelsMore {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            contact_url: None,
            plan_name: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for LevelsMore {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("contact_url")?;
        let field_1 = fields.optional("plan_name")?;
        let rest = fields.rest()?;
        Ok(Self {
            contact_url: field_0,
            plan_name: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for LevelsMore {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "contact_url", &self.contact_url)?;
        crate::models::codec::put_some(out, "plan_name", &self.plan_name)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for LevelsMore {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for LevelsMore {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
