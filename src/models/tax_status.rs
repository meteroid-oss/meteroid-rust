// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How the customer's invoices are taxed: normally, not at all (with an `exemption_reason`), or
/// with the tax due by the customer (reverse charge). `taxable`: taxed at the rates that apply
/// (the default); `exempt`: no tax, the `exemption_reason` printed; `reverse_charge`: no tax
/// charged, the customer accounts for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum TaxStatus {
    Taxable,
    Exempt,
    ReverseCharge,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl TaxStatus {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Taxable => "taxable",
            Self::Exempt => "exempt",
            Self::ReverseCharge => "reverse_charge",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for TaxStatus {
    fn from(value: &str) -> Self {
        match value {
            "taxable" => Self::Taxable,
            "exempt" => Self::Exempt,
            "reverse_charge" => Self::ReverseCharge,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TaxStatus {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for TaxStatus {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for TaxStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for TaxStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for TaxStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for TaxStatus {
    fn encode(&self) -> String {
        self.to_string()
    }
}
