// this file is @generated
use super::portal_access::PortalAccess;

/// What the customer may do with the subscription in the customer portal, by action; an action
/// left out is as the portal policy sets it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortalActions {
    /// Adding seats.
    pub add_seats: Option<PortalAccess>,

    /// Buying an add-on, or more of one.
    pub buy_add_ons: Option<PortalAccess>,

    /// Cancelling the subscription.
    pub cancel: Option<PortalAccess>,

    /// Changing the level of a usage-levels charge; a lower level is a downgrade too.
    pub change_levels: Option<PortalAccess>,

    /// Changing to a lower plan.
    pub downgrade: Option<PortalAccess>,

    /// Removing an add-on, or some of it.
    pub remove_add_ons: Option<PortalAccess>,

    /// Removing seats.
    pub remove_seats: Option<PortalAccess>,

    /// Changing to another option of its plan, e.g. monthly to annual.
    pub switch_option: Option<PortalAccess>,

    /// Changing to a higher plan.
    pub upgrade: Option<PortalAccess>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PortalActions {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_seats: None,
            buy_add_ons: None,
            cancel: None,
            change_levels: None,
            downgrade: None,
            remove_add_ons: None,
            remove_seats: None,
            switch_option: None,
            upgrade: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_seats`.
    #[must_use]
    pub fn add_seats(mut self, add_seats: impl Into<PortalAccess>) -> Self {
        self.add_seats = Some(add_seats.into());
        self
    }

    /// Sets `buy_add_ons`.
    #[must_use]
    pub fn buy_add_ons(mut self, buy_add_ons: impl Into<PortalAccess>) -> Self {
        self.buy_add_ons = Some(buy_add_ons.into());
        self
    }

    /// Sets `cancel`.
    #[must_use]
    pub fn cancel(mut self, cancel: impl Into<PortalAccess>) -> Self {
        self.cancel = Some(cancel.into());
        self
    }

    /// Sets `change_levels`.
    #[must_use]
    pub fn change_levels(mut self, change_levels: impl Into<PortalAccess>) -> Self {
        self.change_levels = Some(change_levels.into());
        self
    }

    /// Sets `downgrade`.
    #[must_use]
    pub fn downgrade(mut self, downgrade: impl Into<PortalAccess>) -> Self {
        self.downgrade = Some(downgrade.into());
        self
    }

    /// Sets `remove_add_ons`.
    #[must_use]
    pub fn remove_add_ons(mut self, remove_add_ons: impl Into<PortalAccess>) -> Self {
        self.remove_add_ons = Some(remove_add_ons.into());
        self
    }

    /// Sets `remove_seats`.
    #[must_use]
    pub fn remove_seats(mut self, remove_seats: impl Into<PortalAccess>) -> Self {
        self.remove_seats = Some(remove_seats.into());
        self
    }

    /// Sets `switch_option`.
    #[must_use]
    pub fn switch_option(mut self, switch_option: impl Into<PortalAccess>) -> Self {
        self.switch_option = Some(switch_option.into());
        self
    }

    /// Sets `upgrade`.
    #[must_use]
    pub fn upgrade(mut self, upgrade: impl Into<PortalAccess>) -> Self {
        self.upgrade = Some(upgrade.into());
        self
    }
}

impl crate::models::codec::Decode for PortalActions {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_seats")?;
        let field_1 = fields.optional("buy_add_ons")?;
        let field_2 = fields.optional("cancel")?;
        let field_3 = fields.optional("change_levels")?;
        let field_4 = fields.optional("downgrade")?;
        let field_5 = fields.optional("remove_add_ons")?;
        let field_6 = fields.optional("remove_seats")?;
        let field_7 = fields.optional("switch_option")?;
        let field_8 = fields.optional("upgrade")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_seats: field_0,
            buy_add_ons: field_1,
            cancel: field_2,
            change_levels: field_3,
            downgrade: field_4,
            remove_add_ons: field_5,
            remove_seats: field_6,
            switch_option: field_7,
            upgrade: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PortalActions {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_seats", &self.add_seats)?;
        crate::models::codec::put_some(out, "buy_add_ons", &self.buy_add_ons)?;
        crate::models::codec::put_some(out, "cancel", &self.cancel)?;
        crate::models::codec::put_some(out, "change_levels", &self.change_levels)?;
        crate::models::codec::put_some(out, "downgrade", &self.downgrade)?;
        crate::models::codec::put_some(out, "remove_add_ons", &self.remove_add_ons)?;
        crate::models::codec::put_some(out, "remove_seats", &self.remove_seats)?;
        crate::models::codec::put_some(out, "switch_option", &self.switch_option)?;
        crate::models::codec::put_some(out, "upgrade", &self.upgrade)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PortalActions {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PortalActions {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
