// this file is @generated
use super::extra_recurring_billing_type_enum::ExtraRecurringBillingTypeEnum;

#[derive(Clone, Debug, PartialEq)]
pub struct ExtraRecurringFeeStructure {
    pub billing_type: ExtraRecurringBillingTypeEnum,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ExtraRecurringFeeStructure {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(billing_type: impl Into<ExtraRecurringBillingTypeEnum>) -> Self {
        Self {
            billing_type: billing_type.into(),
            r#type: "EXTRA_RECURRING".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ExtraRecurringFeeStructure {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("billing_type")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            billing_type: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ExtraRecurringFeeStructure {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("billing_type", &self.billing_type)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ExtraRecurringFeeStructure {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ExtraRecurringFeeStructure {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
