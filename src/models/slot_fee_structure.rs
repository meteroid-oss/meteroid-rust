// this file is @generated
use super::{
    slot_downgrade_policy_enum::SlotDowngradePolicyEnum,
    slot_upgrade_policy_enum::SlotUpgradePolicyEnum,
};

#[derive(Clone, Debug, PartialEq)]
pub struct SlotFeeStructure {
    pub downgrade_policy: SlotDowngradePolicyEnum,

    pub slot_unit_name: String,

    pub r#type: String,

    pub upgrade_policy: SlotUpgradePolicyEnum,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SlotFeeStructure {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        downgrade_policy: impl Into<SlotDowngradePolicyEnum>,
        slot_unit_name: impl Into<String>,
        upgrade_policy: impl Into<SlotUpgradePolicyEnum>,
    ) -> Self {
        Self {
            downgrade_policy: downgrade_policy.into(),
            slot_unit_name: slot_unit_name.into(),
            r#type: "SLOT".into(),
            upgrade_policy: upgrade_policy.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SlotFeeStructure {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("downgrade_policy")?;
        let field_1 = fields.required("slot_unit_name")?;
        let field_2 = fields.required("type")?;
        let field_3 = fields.required("upgrade_policy")?;
        let rest = fields.rest()?;
        Ok(Self {
            downgrade_policy: field_0,
            slot_unit_name: field_1,
            r#type: field_2,
            upgrade_policy: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SlotFeeStructure {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("downgrade_policy", &self.downgrade_policy)?;
        out.put("slot_unit_name", &self.slot_unit_name)?;
        out.put("type", &self.r#type)?;
        out.put("upgrade_policy", &self.upgrade_policy)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SlotFeeStructure {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SlotFeeStructure {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
