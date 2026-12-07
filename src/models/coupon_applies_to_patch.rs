// this file is @generated
use super::coupon_charge_kind::CouponChargeKind;

/// A merge patch of the scope: a list sent replaces it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouponAppliesToPatch {
    /// The add-ons, by id or code; replaces the list.
    pub add_ons: Option<Option<Vec<String>>>,

    /// Sent alone or with `products`, the charges it discounts are what was sent; past
    /// redemptions keep theirs.
    pub charge_kinds: Option<Option<Vec<CouponChargeKind>>>,

    /// The plans, by id or code; replaces the list.
    pub plans: Option<Option<Vec<String>>>,

    /// The products, by id or code; see `charge_kinds`.
    pub products: Option<Option<Vec<String>>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponAppliesToPatch {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_ons: None,
            charge_kinds: None,
            plans: None,
            products: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<String>>) -> Self {
        self.add_ons = Some(Some(add_ons.into()));
        self
    }

    /// Sends `add_ons` as `null`, clearing it.
    #[must_use]
    pub fn clear_add_ons(mut self) -> Self {
        self.add_ons = Some(None);
        self
    }

    /// Sets `charge_kinds`.
    #[must_use]
    pub fn charge_kinds(mut self, charge_kinds: impl Into<Vec<CouponChargeKind>>) -> Self {
        self.charge_kinds = Some(Some(charge_kinds.into()));
        self
    }

    /// Sends `charge_kinds` as `null`, clearing it.
    #[must_use]
    pub fn clear_charge_kinds(mut self) -> Self {
        self.charge_kinds = Some(None);
        self
    }

    /// Sets `plans`.
    #[must_use]
    pub fn plans(mut self, plans: impl Into<Vec<String>>) -> Self {
        self.plans = Some(Some(plans.into()));
        self
    }

    /// Sends `plans` as `null`, clearing it.
    #[must_use]
    pub fn clear_plans(mut self) -> Self {
        self.plans = Some(None);
        self
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(Some(products.into()));
        self
    }

    /// Sends `products` as `null`, clearing it.
    #[must_use]
    pub fn clear_products(mut self) -> Self {
        self.products = Some(None);
        self
    }
}

impl crate::models::codec::Decode for CouponAppliesToPatch {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.nullable("add_ons")?;
        let field_1 = fields.nullable("charge_kinds")?;
        let field_2 = fields.nullable("plans")?;
        let field_3 = fields.nullable("products")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            charge_kinds: field_1,
            plans: field_2,
            products: field_3,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CouponAppliesToPatch {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "add_ons", &self.add_ons)?;
        crate::models::codec::put_some(out, "charge_kinds", &self.charge_kinds)?;
        crate::models::codec::put_some(out, "plans", &self.plans)?;
        crate::models::codec::put_some(out, "products", &self.products)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CouponAppliesToPatch {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponAppliesToPatch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
