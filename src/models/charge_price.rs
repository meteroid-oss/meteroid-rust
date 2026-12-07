// this file is @generated
use super::{
    cadence::Cadence, credit_grant::CreditGrant, price_credit_unit::PriceCreditUnit,
    price_model::PriceModel,
};

/// A price of a charge in an option, a currency and a cadence.
#[derive(Clone, Debug, PartialEq)]
pub struct ChargePrice {
    /// Monthly when left out.
    pub cadence: Option<Cadence>,

    /// The credit unit the price's amounts are in; none: money.
    pub credit_unit: Option<PriceCreditUnit>,

    /// ISO 4217, read upper-case. One price per option, currency and cadence; one cadence per
    /// option and currency.
    pub currency: String,

    /// A credit pack's grant: what one pack bought gives.
    pub grant: Option<CreditGrant>,

    /// How the price turns the charge's quantity into an amount.
    pub model: PriceModel,

    /// The option's alias, or `*` for every option of the version. An add-on's are `*`.
    pub option: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ChargePrice {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(currency: impl Into<String>, model: impl Into<PriceModel>) -> Self {
        Self {
            cadence: None,
            credit_unit: None,
            currency: currency.into(),
            grant: None,
            model: model.into(),
            option: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `cadence`.
    #[must_use]
    pub fn cadence(mut self, cadence: impl Into<Cadence>) -> Self {
        self.cadence = Some(cadence.into());
        self
    }

    /// Sets `credit_unit`.
    #[must_use]
    pub fn credit_unit(mut self, credit_unit: impl Into<PriceCreditUnit>) -> Self {
        self.credit_unit = Some(credit_unit.into());
        self
    }

    /// Sets `grant`.
    #[must_use]
    pub fn grant(mut self, grant: impl Into<CreditGrant>) -> Self {
        self.grant = Some(grant.into());
        self
    }

    /// Sets `option`.
    #[must_use]
    pub fn option(mut self, option: impl Into<String>) -> Self {
        self.option = Some(option.into());
        self
    }
}

impl crate::models::codec::Decode for ChargePrice {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("cadence")?;
        let field_1 = fields.optional("credit_unit")?;
        let field_2 = fields.required("currency")?;
        let field_3 = fields.optional("grant")?;
        let field_4 = fields.required("model")?;
        let field_5 = fields.optional("option")?;
        let rest = fields.rest()?;
        Ok(Self {
            cadence: field_0,
            credit_unit: field_1,
            currency: field_2,
            grant: field_3,
            model: field_4,
            option: field_5,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ChargePrice {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "cadence", &self.cadence)?;
        crate::models::codec::put_some(out, "credit_unit", &self.credit_unit)?;
        out.put("currency", &self.currency)?;
        crate::models::codec::put_some(out, "grant", &self.grant)?;
        out.put("model", &self.model)?;
        crate::models::codec::put_some(out, "option", &self.option)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ChargePrice {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ChargePrice {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
