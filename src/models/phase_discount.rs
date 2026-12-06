// this file is @generated
use super::{add_on_ref::AddOnRef, discount_value::DiscountValue};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseDiscount {
    /// Only these add-ons' lines; the whole invoice when empty.
    pub add_ons: Vec<AddOnRef>,

    pub discount: DiscountValue,

    /// Absent: the whole phase.
    pub months: Option<i32>,

    /// `discount`: names this variant of `PhasePromotion`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseDiscount {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(add_ons: Vec<AddOnRef>, discount: impl Into<DiscountValue>) -> Self {
        Self {
            add_ons,
            discount: discount.into(),
            months: None,
            r#type: "discount".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(months.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseDiscount {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("add_ons")?;
        let field_1 = fields.required("discount")?;
        let field_2 = fields.optional("months")?;
        let field_3 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            discount: field_1,
            months: field_2,
            r#type: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseDiscount {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("add_ons", &self.add_ons)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseDiscount {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseDiscount {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
