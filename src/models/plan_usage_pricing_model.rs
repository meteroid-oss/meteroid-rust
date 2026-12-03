// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    dimension_rates_plan_pricing::DimensionRatesPlanPricing,
    matrix_plan_pricing::MatrixPlanPricing, package_plan_pricing::PackagePlanPricing,
    per_unit_plan_pricing::PerUnitPlanPricing, percentage_pricing::PercentagePricing,
    plan_usage_pricing_model_dynamic::PlanUsagePricingModelDynamic,
    rate_card_plan_pricing::RateCardPlanPricing, tiered_plan_pricing::TieredPlanPricing,
    volume_plan_pricing::VolumePlanPricing,
};
use crate::models::codec;

/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PlanUsagePricingModel {
    PerUnit(PerUnitPlanPricing),
    Tiered(TieredPlanPricing),
    Volume(VolumePlanPricing),
    Package(PackagePlanPricing),
    Matrix(MatrixPlanPricing),
    RateCard(RateCardPlanPricing),
    DimensionRates(DimensionRatesPlanPricing),
    Percentage(PercentagePricing),
    Dynamic(PlanUsagePricingModelDynamic),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PlanUsagePricingModel {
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

impl From<PerUnitPlanPricing> for PlanUsagePricingModel {
    fn from(value: PerUnitPlanPricing) -> Self {
        Self::PerUnit(value)
    }
}

impl From<TieredPlanPricing> for PlanUsagePricingModel {
    fn from(value: TieredPlanPricing) -> Self {
        Self::Tiered(value)
    }
}

impl From<VolumePlanPricing> for PlanUsagePricingModel {
    fn from(value: VolumePlanPricing) -> Self {
        Self::Volume(value)
    }
}

impl From<PackagePlanPricing> for PlanUsagePricingModel {
    fn from(value: PackagePlanPricing) -> Self {
        Self::Package(value)
    }
}

impl From<MatrixPlanPricing> for PlanUsagePricingModel {
    fn from(value: MatrixPlanPricing) -> Self {
        Self::Matrix(value)
    }
}

impl From<RateCardPlanPricing> for PlanUsagePricingModel {
    fn from(value: RateCardPlanPricing) -> Self {
        Self::RateCard(value)
    }
}

impl From<DimensionRatesPlanPricing> for PlanUsagePricingModel {
    fn from(value: DimensionRatesPlanPricing) -> Self {
        Self::DimensionRates(value)
    }
}

impl From<PercentagePricing> for PlanUsagePricingModel {
    fn from(value: PercentagePricing) -> Self {
        Self::Percentage(value)
    }
}

impl From<PlanUsagePricingModelDynamic> for PlanUsagePricingModel {
    fn from(value: PlanUsagePricingModelDynamic) -> Self {
        Self::Dynamic(value)
    }
}

impl Serialize for PlanUsagePricingModel {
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

impl<'de> Deserialize<'de> for PlanUsagePricingModel {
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
