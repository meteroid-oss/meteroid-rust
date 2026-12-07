// this file is @generated
use super::{
    charge::Charge, charge_price::ChargePrice, phase_new_product::PhaseNewProduct,
    price_id::PriceId, price_model::PriceModel,
    subscription_price_component_id::SubscriptionPriceComponentId,
};

/// A charge a phase prices, adds or removes: one of the subscription's (`charge`), one of the
/// plan's (`plan_charge`), or one it adds (`added`, or `new_product` for a product it makes). A
/// charge named is priced by one amount (`price`), an amount in each option and currency the plan
/// sells it in (`prices`, a plan's phases, as its charges list them), a price of any model
/// (`model`) or a catalog price of its product (`price_id`), or `removed`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhaseCharge {
    /// A charge the phase adds, with one price in the subscription's currency, or none and a
    /// catalog price of its product (`price_id`): the next phase restating it continues it, one
    /// leaving it out ends it.
    pub added: Option<Charge>,

    /// The subscription's charge, in a subscription's timeline: the `id` its charge reads on
    /// `GET /subscriptions/{id_or_external_id}` (`sub_price_…`).
    pub charge: Option<SubscriptionPriceComponentId>,

    /// A price of any model, in the subscription's currency and major units, on the charge's
    /// cadence: the charge keeps how it bills its product. Read when v2 can express it.
    pub model: Option<PriceModel>,

    /// Read only.
    pub name: Option<String>,

    /// A charge the phase adds for a product it makes, as `added`; read so until the phase is
    /// set, then as `added`.
    pub new_product: Option<PhaseNewProduct>,

    /// The plan's charge, by its id or its product's code: of the plan this phase or an earlier
    /// one switches to, else of the plan bought. In a subscription's timeline, a charge of the
    /// plan it is on is named by id only: the `plan_charge` its charge reads on
    /// `GET /subscriptions/{id_or_external_id}` (`price_…`).
    pub plan_charge: Option<String>,

    /// One amount, in the subscription's currency: a rate, a seat's or a unit's price, or a
    /// capacity's base rate.
    pub price: Option<rust_decimal::Decimal>,

    /// A catalog price of the charge's product, in the subscription's currency.
    pub price_id: Option<PriceId>,

    /// A plan's phase: the plan charge's price in each option and currency the plan sells it in,
    /// as its `charges` list them (any model; `option` `*` for every option), every one of them;
    /// a subscription takes its own option's and currency's. Needed for a charge sold at several
    /// prices, where one `price` or `model` would name none.
    pub prices: Option<Vec<ChargePrice>>,

    /// Billed nothing over the phase; the next phase not removing it bills it again.
    pub removed: Option<bool>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PhaseCharge {
    /// Creates a value with every field unset.
    #[must_use]
    pub fn new() -> Self {
        Self {
            added: None,
            charge: None,
            model: None,
            name: None,
            new_product: None,
            plan_charge: None,
            price: None,
            price_id: None,
            prices: None,
            removed: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `added`.
    #[must_use]
    pub fn added(mut self, added: impl Into<Charge>) -> Self {
        self.added = Some(added.into());
        self
    }

    /// Sets `charge`.
    #[must_use]
    pub fn charge(mut self, charge: impl Into<SubscriptionPriceComponentId>) -> Self {
        self.charge = Some(charge.into());
        self
    }

    /// Sets `model`.
    #[must_use]
    pub fn model(mut self, model: impl Into<PriceModel>) -> Self {
        self.model = Some(model.into());
        self
    }

    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Sets `new_product`.
    #[must_use]
    pub fn new_product(mut self, new_product: impl Into<PhaseNewProduct>) -> Self {
        self.new_product = Some(new_product.into());
        self
    }

    /// Sets `plan_charge`.
    #[must_use]
    pub fn plan_charge(mut self, plan_charge: impl Into<String>) -> Self {
        self.plan_charge = Some(plan_charge.into());
        self
    }

    /// Sets `price`.
    #[must_use]
    pub fn price(mut self, price: impl Into<rust_decimal::Decimal>) -> Self {
        self.price = Some(price.into());
        self
    }

    /// Sets `price_id`.
    #[must_use]
    pub fn price_id(mut self, price_id: impl Into<PriceId>) -> Self {
        self.price_id = Some(price_id.into());
        self
    }

    /// Sets `prices`.
    #[must_use]
    pub fn prices(mut self, prices: impl Into<Vec<ChargePrice>>) -> Self {
        self.prices = Some(prices.into());
        self
    }

    /// Sets `removed`.
    #[must_use]
    pub fn removed(mut self, removed: impl Into<bool>) -> Self {
        self.removed = Some(removed.into());
        self
    }
}

impl crate::models::codec::Decode for PhaseCharge {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("added")?;
        let field_1 = fields.optional("charge")?;
        let field_2 = fields.optional("model")?;
        let field_3 = fields.optional("name")?;
        let field_4 = fields.optional("new_product")?;
        let field_5 = fields.optional("plan_charge")?;
        let field_6 = fields.optional("price")?;
        let field_7 = fields.optional("price_id")?;
        let field_8 = fields.optional("prices")?;
        let field_9 = fields.optional("removed")?;
        let rest = fields.rest()?;
        Ok(Self {
            added: field_0,
            charge: field_1,
            model: field_2,
            name: field_3,
            new_product: field_4,
            plan_charge: field_5,
            price: field_6,
            price_id: field_7,
            prices: field_8,
            removed: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PhaseCharge {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "added", &self.added)?;
        crate::models::codec::put_some(out, "charge", &self.charge)?;
        crate::models::codec::put_some(out, "model", &self.model)?;
        crate::models::codec::put_some(out, "name", &self.name)?;
        crate::models::codec::put_some(out, "new_product", &self.new_product)?;
        crate::models::codec::put_some(out, "plan_charge", &self.plan_charge)?;
        crate::models::codec::put_some(out, "price", &self.price)?;
        crate::models::codec::put_some(out, "price_id", &self.price_id)?;
        crate::models::codec::put_some(out, "prices", &self.prices)?;
        crate::models::codec::put_some(out, "removed", &self.removed)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PhaseCharge {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PhaseCharge {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
