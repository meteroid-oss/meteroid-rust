// this file is @generated
use super::{charge::Charge, charge_override::ChargeOverride};

/// How an amendment changes the subscription's charges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChargeChanges {
    /// Charges beside the plan's, each with one price in the subscription's currency.
    pub add: Option<Vec<Charge>>,

    /// Charges of the subscription at another price.
    pub edit: Option<Vec<ChargeOverride>>,

    /// Charges removed, by product code.
    pub remove: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChargeChanges {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add: None,
            edit: None,
            remove: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add`.
    #[must_use]
    #[allow(clippy::should_implement_trait)]
    pub fn add(mut self, add: impl Into<Vec<Charge>>) -> Self {
        self.add = Some(add.into());
        self
    }

    /// Sets `edit`.
    #[must_use]
    pub fn edit(mut self, edit: impl Into<Vec<ChargeOverride>>) -> Self {
        self.edit = Some(edit.into());
        self
    }

    /// Sets `remove`.
    #[must_use]
    pub fn remove(mut self, remove: impl Into<Vec<String>>) -> Self {
        self.remove = Some(remove.into());
        self
    }
}

impl crate::models::codec::Decode for ChargeChanges {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add")?;
        let field_1 = fields.optional("edit")?;
        let field_2 = fields.optional("remove")?;
        let rest = fields.rest()?;
        Ok(Self {
            add: field_0,
            edit: field_1,
            remove: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChargeChanges {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add", &self.add)?;
        crate::models::codec::put_some(out, "edit", &self.edit)?;
        crate::models::codec::put_some(out, "remove", &self.remove)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChargeChanges {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChargeChanges {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
