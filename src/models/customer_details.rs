// this file is @generated
use super::{address::Address, customer_id::CustomerId};

#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CustomerDetails {
    pub alias: Option<String>,

    pub billing_address: Option<Address>,

    pub email: Option<String>,

    pub id: CustomerId,

    pub name: String,

    pub snapshot_at: chrono::DateTime<chrono::Utc>,

    pub vat_number: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl CustomerDetails {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        id: impl Into<CustomerId>,
        name: impl Into<String>,
        snapshot_at: chrono::DateTime<chrono::Utc>,
    ) -> Self {
        Self {
            alias: None,
            billing_address: None,
            email: None,
            id: id.into(),
            name: name.into(),
            snapshot_at,
            vat_number: None,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for CustomerDetails {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("alias")?;
        let field_1 = fields.optional("billing_address")?;
        let field_2 = fields.optional("email")?;
        let field_3 = fields.required("id")?;
        let field_4 = fields.required("name")?;
        let field_5 = fields.required("snapshot_at")?;
        let field_6 = fields.optional("vat_number")?;
        let rest = fields.rest()?;
        Ok(Self {
            alias: field_0,
            billing_address: field_1,
            email: field_2,
            id: field_3,
            name: field_4,
            snapshot_at: field_5,
            vat_number: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for CustomerDetails {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "alias", &self.alias)?;
        crate::models::codec::put_some(out, "billing_address", &self.billing_address)?;
        crate::models::codec::put_some(out, "email", &self.email)?;
        out.put("id", &self.id)?;
        out.put("name", &self.name)?;
        out.put("snapshot_at", &self.snapshot_at)?;
        crate::models::codec::put_some(out, "vat_number", &self.vat_number)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for CustomerDetails {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for CustomerDetails {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
