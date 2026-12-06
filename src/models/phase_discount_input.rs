// this file is @generated
use super::{catalog_key::CatalogKey, discount_value::DiscountValue};

#[derive(Clone, Debug, PartialEq)]
pub struct PhaseDiscountInput {
    /// Only these add-ons' lines, by code or id (or as read); the whole invoice when left out.
    pub add_ons: Option<Vec<CatalogKey>>,

    pub discount: DiscountValue,

    /// 1 to 120, shorter than the phase; the whole phase when left out.
    pub months: Option<Option<i32>>,

    /// `discount`: names this variant of `PhasePromotionInput`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseDiscountInput {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(discount: impl Into<DiscountValue>) -> Self {
        Self {
            add_ons: None,
            discount: discount.into(),
            months: None,
            r#type: "discount".into(),
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<CatalogKey>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `months`.
    #[must_use]
    pub fn months(mut self, months: impl Into<i32>) -> Self {
        self.months = Some(Some(months.into()));
        self
    }

    /// Sends `months` as `null`, clearing it.
    #[must_use]
    pub fn clear_months(mut self) -> Self {
        self.months = Some(None);
        self
    }
}

impl crate::models::codec::Decode for PhaseDiscountInput {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.required("discount")?;
        let field_2 = fields.nullable("months")?;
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

impl crate::models::codec::Encode for PhaseDiscountInput {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        out.put("discount", &self.discount)?;
        crate::models::codec::put_some(out, "months", &self.months)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseDiscountInput {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseDiscountInput {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
