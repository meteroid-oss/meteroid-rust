// this file is @generated
use super::seat_activation::SeatActivation;

/// A new count of a managed quantity: `set` or `delta`, not both.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeQuantity {
    /// When an increase is in force: `immediate` (the default) or `on_payment` of its invoice. A
    /// decrease follows the quantity's policy either way.
    pub activation: Option<SeatActivation>,

    /// The change of the count: `"+1"`, `"-2"`.
    pub delta: Option<Option<String>>,

    /// The count to hold.
    pub set: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChangeQuantity {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            activation: None,
            delta: None,
            set: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `activation`.
    #[must_use]
    pub fn activation(mut self, activation: impl Into<SeatActivation>) -> Self {
        self.activation = Some(activation.into());
        self
    }

    /// Sets `delta`.
    #[must_use]
    pub fn delta(mut self, delta: impl Into<String>) -> Self {
        self.delta = Some(Some(delta.into()));
        self
    }

    /// Sends `delta` as `null`, clearing it.
    #[must_use]
    pub fn clear_delta(mut self) -> Self {
        self.delta = Some(None);
        self
    }

    /// Sets `set`.
    #[must_use]
    pub fn set(mut self, set: impl Into<String>) -> Self {
        self.set = Some(Some(set.into()));
        self
    }

    /// Sends `set` as `null`, clearing it.
    #[must_use]
    pub fn clear_set(mut self) -> Self {
        self.set = Some(None);
        self
    }
}

impl crate::models::codec::Decode for ChangeQuantity {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("activation")?;
        let field_1 = fields.nullable("delta")?;
        let field_2 = fields.nullable("set")?;
        let rest = fields.rest()?;
        Ok(Self {
            activation: field_0,
            delta: field_1,
            set: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChangeQuantity {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "activation", &self.activation)?;
        crate::models::codec::put_some(out, "delta", &self.delta)?;
        crate::models::codec::put_some(out, "set", &self.set)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChangeQuantity {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChangeQuantity {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
