// this file is @generated

/// The whole amount due received outside Meteroid.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkPaid {
    /// When it was received, at most a day ahead; now when left out.
    pub paid_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// The transfer's reference.
    pub reference: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl MarkPaid {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            paid_at: None,
            reference: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `paid_at`.
    #[must_use]
    pub fn paid_at(mut self, paid_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.paid_at = Some(Some(paid_at.into()));
        self
    }

    /// Sends `paid_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_paid_at(mut self) -> Self {
        self.paid_at = Some(None);
        self
    }

    /// Sets `reference`.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(Some(reference.into()));
        self
    }

    /// Sends `reference` as `null`, clearing it.
    #[must_use]
    pub fn clear_reference(mut self) -> Self {
        self.reference = Some(None);
        self
    }
}

impl crate::models::codec::Decode for MarkPaid {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("paid_at")?;
        let field_1 = fields.nullable("reference")?;
        let rest = fields.rest()?;
        Ok(Self {
            paid_at: field_0,
            reference: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for MarkPaid {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "paid_at", &self.paid_at)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for MarkPaid {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for MarkPaid {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
