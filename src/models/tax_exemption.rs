// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Why a tax applies at no rate: `reverse_charge`, the tax is due by the customer;
/// `tax_exempt`, the customer is exempt; `not_registered`, no tax applied and no reason is known
/// (no country, tax resolved outside Meteroid…); `export`, sold outside the seller's territory;
/// `no_vat_territory`, taxable where VAT does not apply in the seller's own territory.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TaxExemption {
    ReverseCharge,
    TaxExempt,
    NotRegistered,
    Export,
    NoVatTerritory,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TaxExemption {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::ReverseCharge => "reverse_charge",
            Self::TaxExempt => "tax_exempt",
            Self::NotRegistered => "not_registered",
            Self::Export => "export",
            Self::NoVatTerritory => "no_vat_territory",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TaxExemption {
    fn from(value: &str) -> Self {
        match value {
            "reverse_charge" => Self::ReverseCharge,
            "tax_exempt" => Self::TaxExempt,
            "not_registered" => Self::NotRegistered,
            "export" => Self::Export,
            "no_vat_territory" => Self::NoVatTerritory,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TaxExemption {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TaxExemption {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TaxExemption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TaxExemption {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TaxExemption {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TaxExemption {
    fn encode(&self) -> String {
        self.to_string()
    }
}
