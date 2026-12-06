// this file is @generated
use super::{add_on_changes::AddOnChanges, charge_changes::ChargeChanges, when::When};

/// Changes to a subscription's charges and add-ons, its plan kept.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmendSubscription {
    /// Add-ons added, held at another quantity or removed.
    pub add_ons: Option<AddOnChanges>,

    /// Charges added, repriced or removed.
    pub charges: Option<ChargeChanges>,

    /// Required: `immediate` or `period_end`.
    pub when: Option<Option<When>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AmendSubscription {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_ons: None,
            charges: None,
            when: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<AddOnChanges>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `charges`.
    #[must_use]
    pub fn charges(mut self, charges: impl Into<ChargeChanges>) -> Self {
        self.charges = Some(charges.into());
        self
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

impl crate::models::codec::Decode for AmendSubscription {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.optional("charges")?;
        let field_2 = fields.nullable("when")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            charges: field_1,
            when: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AmendSubscription {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "charges", &self.charges)?;
        crate::models::codec::put_some(out, "when", &self.when)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AmendSubscription {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AmendSubscription {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
