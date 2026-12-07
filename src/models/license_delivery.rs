// this file is @generated
use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a license reaches its installation: `online`, activated once with a one-time code then
/// refreshed by the installation; `offline`, signed at once for an air-gapped installation, never
/// refreshed; `ephemeral`, a reusable code for CI and other short-lived installations, each
/// activation getting a license of `ephemeral_hours`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum LicenseDelivery {
    Online,
    Offline,
    Ephemeral,
    /// A value this version of the SDK does not know yet.
    Unknown(String),
}

impl LicenseDelivery {
    /// The value as sent on the wire.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Online => "online",
            Self::Offline => "offline",
            Self::Ephemeral => "ephemeral",
            Self::Unknown(value) => value,
        }
    }
}

impl From<&str> for LicenseDelivery {
    fn from(value: &str) -> Self {
        match value {
            "online" => Self::Online,
            "offline" => Self::Offline,
            "ephemeral" => Self::Ephemeral,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for LicenseDelivery {
    fn from(value: String) -> Self {
        Self::from(value.as_str())
    }
}

impl std::str::FromStr for LicenseDelivery {
    type Err = std::convert::Infallible;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl fmt::Display for LicenseDelivery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for LicenseDelivery {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for LicenseDelivery {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(|value| Self::from(value.as_str()))
    }
}

impl crate::request::QueryParamValue for LicenseDelivery {
    fn encode(&self) -> String {
        self.to_string()
    }
}
