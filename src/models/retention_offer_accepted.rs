// this file is @generated

/// The offer applied; the subscription stays.
#[derive(Clone, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct RetentionOfferAccepted {
    /// When the discount or the plan change applies; absent for a contact request.
    pub effective_date: Option<chrono::NaiveDate>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RetentionOfferAccepted {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            effective_date: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RetentionOfferAccepted {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("effective_date")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_date: field_0,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RetentionOfferAccepted {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "effective_date", &self.effective_date)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RetentionOfferAccepted {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RetentionOfferAccepted {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
