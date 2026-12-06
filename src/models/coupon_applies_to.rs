// this file is @generated

/// What a coupon may be redeemed with. Neither plans nor add-ons: anything. Scoped to add-ons
/// only, it discounts their lines alone. A coupon giving an offer is scoped to plans only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CouponAppliesTo {
    /// By code (id or code on input).
    pub add_ons: Option<Vec<String>>,

    /// By code (id or code on input).
    pub plans: Option<Vec<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CouponAppliesTo {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            add_ons: None,
            plans: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `add_ons`.
    #[must_use]
    pub fn add_ons(mut self, add_ons: impl Into<Vec<String>>) -> Self {
        self.add_ons = Some(add_ons.into());
        self
    }

    /// Sets `plans`.
    #[must_use]
    pub fn plans(mut self, plans: impl Into<Vec<String>>) -> Self {
        self.plans = Some(plans.into());
        self
    }
}

impl crate::models::codec::Decode for CouponAppliesTo {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("add_ons")?;
        let field_1 = fields.optional("plans")?;
        let rest = fields.rest()?;
        Ok(Self {
            add_ons: field_0,
            plans: field_1,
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
        crate::models::codec::put_some(out, "plans", &self.plans)?;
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
