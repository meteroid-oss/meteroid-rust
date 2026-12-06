// this file is @generated
use super::{rate_input::RateInput, rate_removal::RateRemoval};

/// Rates set and keys removed together, all from one day (today when left out). Keys not
/// listed keep their rates; a repeated batch changes nothing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SetRates {
    /// The day the whole batch takes effect; today when left out. Only a key's first rate in a
    /// currency may start on a past day.
    pub effective_from: Option<Option<chrono::NaiveDate>>,

    /// Rates to set, 5,000 at most.
    pub rates: Option<Vec<RateInput>>,

    /// Keys to remove, 5,000 at most.
    pub remove: Option<Vec<RateRemoval>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SetRates {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            effective_from: None,
            rates: None,
            remove: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `effective_from`.
    #[must_use]
    pub fn effective_from(mut self, effective_from: impl Into<chrono::NaiveDate>) -> Self {
        self.effective_from = Some(Some(effective_from.into()));
        self
    }

    /// Sends `effective_from` as `null`, clearing it.
    #[must_use]
    pub fn clear_effective_from(mut self) -> Self {
        self.effective_from = Some(None);
        self
    }

    /// Sets `rates`.
    #[must_use]
    pub fn rates(mut self, rates: impl Into<Vec<RateInput>>) -> Self {
        self.rates = Some(rates.into());
        self
    }

    /// Sets `remove`.
    #[must_use]
    pub fn remove(mut self, remove: impl Into<Vec<RateRemoval>>) -> Self {
        self.remove = Some(remove.into());
        self
    }
}

impl crate::models::codec::Decode for SetRates {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("effective_from")?;
        let field_1 = fields.optional("rates")?;
        let field_2 = fields.optional("remove")?;
        let rest = fields.rest()?;
        Ok(Self {
            effective_from: field_0,
            rates: field_1,
            remove: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SetRates {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "effective_from", &self.effective_from)?;
        crate::models::codec::put_some(out, "rates", &self.rates)?;
        crate::models::codec::put_some(out, "remove", &self.remove)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SetRates {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SetRates {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
