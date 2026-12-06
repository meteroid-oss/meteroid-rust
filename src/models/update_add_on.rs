// this file is @generated
use super::{charge_price::ChargePrice, entitlement_input::EntitlementInput};

/// A merge patch. `prices` replaces every price of the charge; how it bills never changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UpdateAddOn {
    /// 4,096 characters at most; `null` clears it.
    pub description: Option<Option<String>>,

    /// Replaces its rows: one sent the same keeps its id and history, one changed is succeeded,
    /// one left out is revoked; `[]` revokes them all.
    pub entitlements: Option<Option<Vec<EntitlementInput>>>,

    /// How many a subscription may hold, 1 or more; `null`: no limit.
    pub max_instances: Option<Option<i32>>,

    /// 1 to 255 characters; it cannot be cleared.
    pub name: Option<Option<String>>,

    /// Replaces every price of the charge: one per currency and cadence, each `*`. Prices
    /// billing the add-on another way than it bills are refused (`not_expressible`).
    pub prices: Option<Option<Vec<ChargePrice>>>,

    /// Customers may add it themselves (portal, checkout).
    pub self_serviceable: Option<Option<bool>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl UpdateAddOn {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            description: None,
            entitlements: None,
            max_instances: None,
            name: None,
            prices: None,
            self_serviceable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `description`.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(Some(description.into()));
        self
    }

    /// Sends `description` as `null`, clearing it.
    #[must_use]
    pub fn clear_description(mut self) -> Self {
        self.description = Some(None);
        self
    }

    /// Sets `entitlements`.
    #[must_use]
    pub fn entitlements(mut self, entitlements: impl Into<Vec<EntitlementInput>>) -> Self {
        self.entitlements = Some(Some(entitlements.into()));
        self
    }

    /// Sends `entitlements` as `null`, clearing it.
    #[must_use]
    pub fn clear_entitlements(mut self) -> Self {
        self.entitlements = Some(None);
        self
    }

    /// Sets `max_instances`.
    #[must_use]
    pub fn max_instances(mut self, max_instances: impl Into<i32>) -> Self {
        self.max_instances = Some(Some(max_instances.into()));
        self
    }

    /// Sends `max_instances` as `null`, clearing it.
    #[must_use]
    pub fn clear_max_instances(mut self) -> Self {
        self.max_instances = Some(None);
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(Some(name.into()));
        self
    }

    /// Sends `name` as `null`, clearing it.
    #[must_use]
    pub fn clear_name(mut self) -> Self {
        self.name = Some(None);
        self
    }

    /// Sets `prices`.
    #[must_use]
    pub fn prices(mut self, prices: impl Into<Vec<ChargePrice>>) -> Self {
        self.prices = Some(Some(prices.into()));
        self
    }

    /// Sends `prices` as `null`, clearing it.
    #[must_use]
    pub fn clear_prices(mut self) -> Self {
        self.prices = Some(None);
        self
    }

    /// Sets `self_serviceable`.
    #[must_use]
    pub fn self_serviceable(mut self, self_serviceable: impl Into<bool>) -> Self {
        self.self_serviceable = Some(Some(self_serviceable.into()));
        self
    }

    /// Sends `self_serviceable` as `null`, clearing it.
    #[must_use]
    pub fn clear_self_serviceable(mut self) -> Self {
        self.self_serviceable = Some(None);
        self
    }
}

impl crate::models::codec::Decode for UpdateAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("description")?;
        let field_1 = fields.nullable("entitlements")?;
        let field_2 = fields.nullable("max_instances")?;
        let field_3 = fields.nullable("name")?;
        let field_4 = fields.nullable("prices")?;
        let field_5 = fields.nullable("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            description: field_0,
            entitlements: field_1,
            max_instances: field_2,
            name: field_3,
            prices: field_4,
            self_serviceable: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for UpdateAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "max_instances", &self.max_instances)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for UpdateAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for UpdateAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
