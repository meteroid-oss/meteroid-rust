// this file is @generated
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{
    dimension_rates_model::DimensionRatesModel, dynamic_model::DynamicModel, flat_model::FlatModel,
    graduated_model::GraduatedModel, legacy_model::LegacyModel, levels_model::LevelsModel,
    package_model::PackageModel, per_unit_model::PerUnitModel, percentage_model::PercentageModel,
    rate_card_model::RateCardModel, volume_model::VolumeModel,
};
use crate::models::codec;

/// How a price turns the quantity into an amount, by `type`. `flat` prices a quantity of 1
/// only; `dimension_rates`, `rate_card`, `levels`, `percentage` and `dynamic` price metered
/// usage only.
///
/// Variants are told apart by `type`.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PriceModel {
    PerUnit(PerUnitModel),
    Graduated(GraduatedModel),
    Volume(VolumeModel),
    Package(PackageModel),
    Flat(FlatModel),
    DimensionRates(DimensionRatesModel),
    RateCard(RateCardModel),
    Levels(LevelsModel),
    Percentage(PercentageModel),
    Dynamic(DynamicModel),
    Legacy(LegacyModel),
    /// A variant this version of the SDK does not know yet, as received.
    Unknown(serde_json::Value),
}

impl PriceModel {
    /// The `type` value of this variant.
    #[must_use]
    pub fn tag(&self) -> Option<&str> {
        match self {
            Self::PerUnit(_) => Some("per_unit"),
            Self::Graduated(_) => Some("graduated"),
            Self::Volume(_) => Some("volume"),
            Self::Package(_) => Some("package"),
            Self::Flat(_) => Some("flat"),
            Self::DimensionRates(_) => Some("dimension_rates"),
            Self::RateCard(_) => Some("rate_card"),
            Self::Levels(_) => Some("levels"),
            Self::Percentage(_) => Some("percentage"),
            Self::Dynamic(_) => Some("dynamic"),
            Self::Legacy(_) => Some("legacy"),
            Self::Unknown(value) => value.get("type")?.as_str(),
        }
    }
}

impl From<PerUnitModel> for PriceModel {
    fn from(value: PerUnitModel) -> Self {
        Self::PerUnit(value)
    }
}

impl From<GraduatedModel> for PriceModel {
    fn from(value: GraduatedModel) -> Self {
        Self::Graduated(value)
    }
}

impl From<VolumeModel> for PriceModel {
    fn from(value: VolumeModel) -> Self {
        Self::Volume(value)
    }
}

impl From<PackageModel> for PriceModel {
    fn from(value: PackageModel) -> Self {
        Self::Package(value)
    }
}

impl From<FlatModel> for PriceModel {
    fn from(value: FlatModel) -> Self {
        Self::Flat(value)
    }
}

impl From<DimensionRatesModel> for PriceModel {
    fn from(value: DimensionRatesModel) -> Self {
        Self::DimensionRates(value)
    }
}

impl From<RateCardModel> for PriceModel {
    fn from(value: RateCardModel) -> Self {
        Self::RateCard(value)
    }
}

impl From<LevelsModel> for PriceModel {
    fn from(value: LevelsModel) -> Self {
        Self::Levels(value)
    }
}

impl From<PercentageModel> for PriceModel {
    fn from(value: PercentageModel) -> Self {
        Self::Percentage(value)
    }
}

impl From<DynamicModel> for PriceModel {
    fn from(value: DynamicModel) -> Self {
        Self::Dynamic(value)
    }
}

impl From<LegacyModel> for PriceModel {
    fn from(value: LegacyModel) -> Self {
        Self::Legacy(value)
    }
}

impl Serialize for PriceModel {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::PerUnit(value) => codec::internally_tagged(serializer, "type", "per_unit", value),
            Self::Graduated(value) => {
                codec::internally_tagged(serializer, "type", "graduated", value)
            }
            Self::Volume(value) => codec::internally_tagged(serializer, "type", "volume", value),
            Self::Package(value) => codec::internally_tagged(serializer, "type", "package", value),
            Self::Flat(value) => codec::internally_tagged(serializer, "type", "flat", value),
            Self::DimensionRates(value) => {
                codec::internally_tagged(serializer, "type", "dimension_rates", value)
            }
            Self::RateCard(value) => {
                codec::internally_tagged(serializer, "type", "rate_card", value)
            }
            Self::Levels(value) => codec::internally_tagged(serializer, "type", "levels", value),
            Self::Percentage(value) => {
                codec::internally_tagged(serializer, "type", "percentage", value)
            }
            Self::Dynamic(value) => codec::internally_tagged(serializer, "type", "dynamic", value),
            Self::Legacy(value) => codec::internally_tagged(serializer, "type", "legacy", value),
            Self::Unknown(value) => value.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for PriceModel {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let (tag, value) = codec::split_tag(deserializer, "type")?;
        Ok(match tag.as_str() {
            "per_unit" => Self::PerUnit(codec::from_value(value)?),
            "graduated" => Self::Graduated(codec::from_value(value)?),
            "volume" => Self::Volume(codec::from_value(value)?),
            "package" => Self::Package(codec::from_value(value)?),
            "flat" => Self::Flat(codec::from_value(value)?),
            "dimension_rates" => Self::DimensionRates(codec::from_value(value)?),
            "rate_card" => Self::RateCard(codec::from_value(value)?),
            "levels" => Self::Levels(codec::from_value(value)?),
            "percentage" => Self::Percentage(codec::from_value(value)?),
            "dynamic" => Self::Dynamic(codec::from_value(value)?),
            "legacy" => Self::Legacy(codec::from_value(value)?),
            _ => Self::Unknown(value),
        })
    }
}
