// this file is @generated
use super::{charge::Charge, charge_override::ChargeOverride};

/// How a new subscription's charges differ from its plan's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreateCharges {
    /// Charges beside the plan's, each with one price in the subscription's currency, 100 at
    /// most.
    pub add: Option<Vec<Charge>>,

    /// Plan charges at another price, 100 at most.
    pub r#override: Option<Vec<ChargeOverride>>,

    /// Plan charges left out, by product code.
    pub remove: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateCharges {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add: None,
            r#override: None,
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

    /// Sets `override`.
    #[must_use]
    pub fn r#override(mut self, r#override: impl Into<Vec<ChargeOverride>>) -> Self {
        self.r#override = Some(r#override.into());
        self
    }

    /// Sets `remove`.
    #[must_use]
    pub fn remove(mut self, remove: impl Into<Vec<String>>) -> Self {
        self.remove = Some(remove.into());
        self
    }
}

impl crate::models::codec::Decode for CreateCharges {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add")?;
        let field_1 = fields.optional("override")?;
        let field_2 = fields.optional("remove")?;
        let rest = fields.rest()?;
        Ok(Self {
            add: field_0,
            r#override: field_1,
            remove: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateCharges {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add", &self.add)?;
        crate::models::codec::put_some(out, "override", &self.r#override)?;
        crate::models::codec::put_some(out, "remove", &self.remove)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateCharges {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateCharges {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
