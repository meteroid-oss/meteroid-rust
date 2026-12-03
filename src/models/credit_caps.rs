// this file is @generated
use super::credit_cap::CreditCap;

#[derive(Clone, Debug, PartialEq)]
pub struct CreditCaps {
    /// One per denomination; usage charged in a denomination without a cap pauses at zero.
    pub caps: Vec<CreditCap>,

    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CreditCaps {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(caps: Vec<CreditCap>) -> Self {
        Self {
            caps,
            r#type: "invoice_up_to".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CreditCaps {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("caps")?;
        let field_1 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            caps: field_0,
            r#type: field_1,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CreditCaps {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("caps", &self.caps)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CreditCaps {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CreditCaps {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
