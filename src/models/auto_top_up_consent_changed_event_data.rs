// this file is @generated
use super::{customer_ref::CustomerRef, event_actor::EventActor, wallet::Wallet};

/// An automatic top-up was turned on or off, or its terms changed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpConsentChangedEventData {
    pub actor: EventActor,

    pub changed_at: chrono::DateTime<chrono::Utc>,

    pub configuration_revision: Option<String>,

    pub consent_attested_at: Option<chrono::DateTime<chrono::Utc>>,

    pub consent_attested_by: Option<EventActor>,

    /// The wallet's currency, or its credit unit's code.
    pub currency: String,

    pub customer: CustomerRef,

    pub enabled: bool,

    pub previous_configuration_revision: Option<String>,

    /// The wallet, with its automatic top-up as changed, as `GET
    /// /customers/{id}/wallets/{wallet}` reads it.
    pub wallet: Wallet,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpConsentChangedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        actor: EventActor,
        changed_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        customer: CustomerRef,
        enabled: bool,
        wallet: Wallet,
    ) -> Self {
        Self {
            actor,
            changed_at,
            configuration_revision: None,
            consent_attested_at: None,
            consent_attested_by: None,
            currency: currency.into(),
            customer,
            enabled,
            previous_configuration_revision: None,
            wallet,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AutoTopUpConsentChangedEventData {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("actor")?;
        let field_1 = fields.required("changed_at")?;
        let field_2 = fields.optional("configuration_revision")?;
        let field_3 = fields.optional("consent_attested_at")?;
        let field_4 = fields.optional("consent_attested_by")?;
        let field_5 = fields.required("currency")?;
        let field_6 = fields.required("customer")?;
        let field_7 = fields.required("enabled")?;
        let field_8 = fields.optional("previous_configuration_revision")?;
        let field_9 = fields.required("wallet")?;
        let rest = fields.rest()?;
        Ok(Self {
            actor: field_0,
            changed_at: field_1,
            configuration_revision: field_2,
            consent_attested_at: field_3,
            consent_attested_by: field_4,
            currency: field_5,
            customer: field_6,
            enabled: field_7,
            previous_configuration_revision: field_8,
            wallet: field_9,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AutoTopUpConsentChangedEventData {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("actor", &self.actor)?;
        out.put("changed_at", &self.changed_at)?;
        crate::models::codec::put_some(
            out,
            "configuration_revision",
            &self.configuration_revision,
        )?;
        crate::models::codec::put_some(out, "consent_attested_at", &self.consent_attested_at)?;
        crate::models::codec::put_some(out, "consent_attested_by", &self.consent_attested_by)?;
        out.put("currency", &self.currency)?;
        out.put("customer", &self.customer)?;
        out.put("enabled", &self.enabled)?;
        crate::models::codec::put_some(
            out,
            "previous_configuration_revision",
            &self.previous_configuration_revision,
        )?;
        out.put("wallet", &self.wallet)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AutoTopUpConsentChangedEventData {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AutoTopUpConsentChangedEventData {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
