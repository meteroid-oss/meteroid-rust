// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    dimension_rates_plan_pricing::DimensionRatesPlanPricing, matrix_pricing::MatrixPricing,
    package_pricing::PackagePricing, per_unit_pricing::PerUnitPricing,
    percentage_pricing::PercentagePricing, rate_card_pricing::RateCardPricing,
    tiered_pricing::TieredPricing, usage_pricing_model_dynamic::UsagePricingModelDynamic,
    volume_pricing::VolumePricing,
};
use crate::models::codec;

/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum UsagePricingModel {
    PerUnit(PerUnitPricing),
    Tiered(TieredPricing),
    Volume(VolumePricing),
    Package(PackagePricing),
    Matrix(MatrixPricing),
    RateCard(RateCardPricing),
    DimensionRates(DimensionRatesPlanPricing),
    Percentage(PercentagePricing),
    Dynamic(UsagePricingModelDynamic),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl UsagePricingModel {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::PerUnit(_) => Some("PER_UNIT"),
            Self::Tiered(_) => Some("TIERED"),
            Self::Volume(_) => Some("VOLUME"),
            Self::Package(_) => Some("PACKAGE"),
            Self::Matrix(_) => Some("MATRIX"),
            Self::RateCard(_) => Some("RATE_CARD"),
            Self::DimensionRates(_) => Some("DIMENSION_RATES"),
            Self::Percentage(_) => Some("PERCENTAGE"),
            Self::Dynamic(_) => Some("DYNAMIC"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PerUnitPricing> for UsagePricingModel {
    fn from(value: PerUnitPricing) -> Self {
        Self::PerUnit(value)
    }
}

impl From<TieredPricing> for UsagePricingModel {
    fn from(value: TieredPricing) -> Self {
        Self::Tiered(value)
    }
}

impl From<VolumePricing> for UsagePricingModel {
    fn from(value: VolumePricing) -> Self {
        Self::Volume(value)
    }
}

impl From<PackagePricing> for UsagePricingModel {
    fn from(value: PackagePricing) -> Self {
        Self::Package(value)
    }
}

impl From<MatrixPricing> for UsagePricingModel {
    fn from(value: MatrixPricing) -> Self {
        Self::Matrix(value)
    }
}

impl From<RateCardPricing> for UsagePricingModel {
    fn from(value: RateCardPricing) -> Self {
        Self::RateCard(value)
    }
}

impl From<DimensionRatesPlanPricing> for UsagePricingModel {
    fn from(value: DimensionRatesPlanPricing) -> Self {
        Self::DimensionRates(value)
    }
}

impl From<PercentagePricing> for UsagePricingModel {
    fn from(value: PercentagePricing) -> Self {
        Self::Percentage(value)
    }
}

impl From<UsagePricingModelDynamic> for UsagePricingModel {
    fn from(value: UsagePricingModelDynamic) -> Self {
        Self::Dynamic(value)
    }
}

impl Serialize for UsagePricingModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PerUnit(value) => codec::internally_tagged(serializer, "type", "PER_UNIT", value),
            Self::Tiered(value) => codec::internally_tagged(serializer, "type", "TIERED", value),
            Self::Volume(value) => codec::internally_tagged(serializer, "type", "VOLUME", value),
            Self::Package(value) => codec::internally_tagged(serializer, "type", "PACKAGE", value),
            Self::Matrix(value) => codec::internally_tagged(serializer, "type", "MATRIX", value),
            Self::RateCard(value) => {
                codec::internally_tagged(serializer, "type", "RATE_CARD", value)
            }
            Self::DimensionRates(value) => {
                codec::internally_tagged(serializer, "type", "DIMENSION_RATES", value)
            }
            Self::Percentage(value) => {
                codec::internally_tagged(serializer, "type", "PERCENTAGE", value)
            }
            Self::Dynamic(value) => codec::internally_tagged(serializer, "type", "DYNAMIC", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for UsagePricingModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "PER_UNIT" => Self::PerUnit(codec::from_value(value)?),
            "TIERED" => Self::Tiered(codec::from_value(value)?),
            "VOLUME" => Self::Volume(codec::from_value(value)?),
            "PACKAGE" => Self::Package(codec::from_value(value)?),
            "MATRIX" => Self::Matrix(codec::from_value(value)?),
            "RATE_CARD" => Self::RateCard(codec::from_value(value)?),
            "DIMENSION_RATES" => Self::DimensionRates(codec::from_value(value)?),
            "PERCENTAGE" => Self::Percentage(codec::from_value(value)?),
            "DYNAMIC" => Self::Dynamic(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
