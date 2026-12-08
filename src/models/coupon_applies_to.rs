// this file is @generated
use super::coupon_charge_kind::CouponChargeKind;

/// What a coupon may be redeemed with, and the charges it discounts. Neither plans nor add-ons:
/// anything. Scoped to add-ons only, it discounts their lines alone. A coupon giving an offer is
/// scoped to plans only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouponAppliesTo {
    /// By code (id or code on input).
    pub add_ons: Option<Vec<String>>,

    /// The kinds of charge alone its discount takes off ("fixed fees only"); neither these nor
    /// `products`: every charge. Not with `products`.
    pub charge_kinds: Option<Vec<CouponChargeKind>>,

    /// By code (id or code on input).
    pub plans: Option<Vec<String>>,

    /// The products whose charges alone its discount takes off, by code (id or code on input).
    /// Not with `charge_kinds`.
    pub products: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponAppliesTo {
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
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `charge_kinds`.
    #[must_use]
    pub fn charge_kinds(mut self, charge_kinds: impl Into<Vec<CouponChargeKind>>) -> Self {
        self.charge_kinds = Some(charge_kinds.into());
        self
    }

    /// Sets `plans`.
    #[must_use]
    pub fn plans(mut self, plans: impl Into<Vec<String>>) -> Self {
        self.plans = Some(plans.into());
        self
    }

    /// Sets `products`.
    #[must_use]
    pub fn products(mut self, products: impl Into<Vec<String>>) -> Self {
        self.products = Some(products.into());
        self
    }
}

impl crate::models::codec::Decode for CouponAppliesTo {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.optional("charge_kinds")?;
        let field_2 = fields.optional("plans")?;
        let field_3 = fields.optional("products")?;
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

impl crate::models::codec::Encode for CouponAppliesTo {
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

impl serde::Serialize for CouponAppliesTo {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CouponAppliesTo {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
