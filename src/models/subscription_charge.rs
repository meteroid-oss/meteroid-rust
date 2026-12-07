// this file is @generated
use super::{
    add_on_ref::AddOnRef, charge_origin::ChargeOrigin, charge_price::ChargePrice, preset::Preset,
    price_component_id::PriceComponentId, quantity::Quantity,
    subscription_price_component_id::SubscriptionPriceComponentId, timing::Timing,
};

/// A charge the subscription bills, as a plan's charge reads: its one price is the one this
/// subscription is billed (`*`, in its currency and cadence).
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubscriptionCharge {
    /// Usage free each period before a per-unit price applies (metered quantities only).
    pub included: Option<rust_decimal::Decimal>,

    /// Unique within the version; the product's name when left out.
    pub name: Option<String>,

    /// The common composition the charge reads as; on a request, it fills `quantity` and
    /// `timing`.
    pub preset: Option<Preset>,

    /// One per option, currency and cadence, 100 at most; ordered by option position, currency,
    /// cadence. Empty: the product is included for free.
    pub prices: Option<Vec<ChargePrice>>,

    /// The product, by code or id; responses name it by code.
    pub product: String,

    /// How many units it bills; none on a charge that includes its product for free.
    pub quantity: Option<Quantity>,

    /// When it bills; left out of a request, as the quantity implies.
    pub timing: Option<Timing>,

    /// The add-on of a charge from an add-on.
    pub add_on: Option<AddOnRef>,

    /// The subscription's charge, `sub_price_…`, the same across its price changes: what a
    /// timeline edit names by `charge` (a phase pricing it, a dated discount). Absent on an
    /// add-on's charge.
    pub id: Option<SubscriptionPriceComponentId>,

    /// Where the charge comes from.
    pub origin: ChargeOrigin,

    /// The plan charge it bills, `price_…`: what a phase names by `plan_charge`. Absent on a
    /// charge added beside the plan and on an add-on's.
    pub plan_charge: Option<PriceComponentId>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubscriptionCharge {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(product: impl Into<String>, origin: impl Into<ChargeOrigin>) -> Self {
        Self {
            included: None,
            name: None,
            preset: None,
            prices: None,
            product: product.into(),
            quantity: None,
            timing: None,
            add_on: None,
            id: None,
            origin: origin.into(),
            plan_charge: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubscriptionCharge {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("included")?;
        let field_1 = fields.optional("name")?;
        let field_2 = fields.optional("preset")?;
        let field_3 = fields.optional("prices")?;
        let field_4 = fields.required("product")?;
        let field_5 = fields.optional("quantity")?;
        let field_6 = fields.optional("timing")?;
        let field_7 = fields.optional("add_on")?;
        let field_8 = fields.optional("id")?;
        let field_9 = fields.required("origin")?;
        let field_10 = fields.optional("plan_charge")?;
        let rest = fields.rest()?;
        Ok(Self {
            included: field_0,
            name: field_1,
            preset: field_2,
            prices: field_3,
            product: field_4,
            quantity: field_5,
            timing: field_6,
            add_on: field_7,
            id: field_8,
            origin: field_9,
            plan_charge: field_10,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubscriptionCharge {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "included", &self.included)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "preset", &self.preset)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        out.put("product", &self.product)?;
        crate::models::codec::put_some(out, "quantity", &self.quantity)?;
        crate::models::codec::put_some(out, "timing", &self.timing)?;
        crate::models::codec::put_some(out, "add_on", &self.add_on)?;
        crate::models::codec::put_some(out, "id", &self.id)?;
        out.put("origin", &self.origin)?;
        crate::models::codec::put_some(out, "plan_charge", &self.plan_charge)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubscriptionCharge {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubscriptionCharge {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
