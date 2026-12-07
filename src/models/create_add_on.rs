// this file is @generated
use super::{charge::Charge, entitlement_input::EntitlementInput};

/// An add-on to create: a priced charge, with what it grants.
#[derive(Clone, Debug, PartialEq)]
pub struct CreateAddOn {
    /// A priced charge (a quantity or a preset, and a price at least): one price per currency
    /// and cadence, each `*`. How it bills never changes once created.
    pub charge: Charge,

    /// Unique per tenant, immutable; the name's slug when left out.
    pub code: Option<Option<String>>,

    /// 4,096 characters at most.
    pub description: Option<Option<String>>,

    /// Its rows; `add` by default when it is bought several times or per seat, else `raise_to`.
    pub entitlements: Option<Vec<EntitlementInput>>,

    /// How many a subscription may hold, 1 or more; none: no limit. One charging per seat is
    /// held once.
    pub max_instances: Option<Option<i32>>,

    /// 1 to 255 characters.
    pub name: String,

    /// Customers may add it themselves (portal, checkout); `false` when left out.
    pub self_serviceable: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreateAddOn {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(charge: Charge, name: impl Into<String>) -> Self {
        Self {
            charge,
            code: None,
            description: None,
            entitlements: None,
            max_instances: None,
            name: name.into(),
            self_serviceable: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(Some(code.into()));
        self
    }

    /// Sends `code` as `null`, clearing it.
    #[must_use]
    pub fn clear_code(mut self) -> Self {
        self.code = Some(None);
        self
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
        self.entitlements = Some(entitlements.into());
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

    /// Sets `self_serviceable`.
    #[must_use]
    pub fn self_serviceable(mut self, self_serviceable: impl Into<bool>) -> Self {
        self.self_serviceable = Some(self_serviceable.into());
        self
    }
}

impl crate::models::codec::Decode for CreateAddOn {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("charge")?;
        let field_1 = fields.nullable("code")?;
        let field_2 = fields.nullable("description")?;
        let field_3 = fields.optional("entitlements")?;
        let field_4 = fields.nullable("max_instances")?;
        let field_5 = fields.required("name")?;
        let field_6 = fields.optional("self_serviceable")?;
        let rest = fields.rest()?;
        Ok(Self {
            charge: field_0,
            code: field_1,
            description: field_2,
            entitlements: field_3,
            max_instances: field_4,
            name: field_5,
            self_serviceable: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreateAddOn {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("charge", &self.charge)?;
        crate::models::codec::put_some(out, "code", &self.code)?;
        crate::models::codec::put_some(out, "description", &self.description)?;
        crate::models::codec::put_some(out, "entitlements", &self.entitlements)?;
        crate::models::codec::put_some(out, "max_instances", &self.max_instances)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "self_serviceable", &self.self_serviceable)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreateAddOn {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreateAddOn {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
