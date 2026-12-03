// this file is @generated

/// BT-34 / BT-49 — where a party receives e-invoices.
#[derive(Clone, Debug, PartialEq)]
pub struct ElectronicAddress {
    /// CEF EAS scheme: `0225` for the French e-invoicing directory, `0088` for a GLN,
    /// `EM` for an email.
    pub scheme: String,

    /// The address under the scheme. For `0225`: the SIREN, optionally followed by
    /// `_`-separated parts such as a SIRET and a routing code.
    pub value: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl ElectronicAddress {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(scheme: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            scheme: scheme.into(),
            value: value.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for ElectronicAddress {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("scheme")?;
        let field_1 = fields.required("value")?;
        let rest = fields.rest()?;
        Ok(Self {
            scheme: field_0,
            value: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for ElectronicAddress {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("scheme", &self.scheme)?;
        out.put("value", &self.value)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for ElectronicAddress {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for ElectronicAddress {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
