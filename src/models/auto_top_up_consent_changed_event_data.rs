// this file is @generated
use super::{actor::Actor, customer_id::CustomerId};

/// The authorization of a wallet's automatic top-up was given, changed or withdrawn.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AutoTopUpConsentChangedEventData {
    /// Who gave, changed or withdrew the authorization.
    pub actor: Actor,

    /// When the authorization changed.
    pub changed_at: chrono::DateTime<chrono::Utc>,

    /// Identifies the terms authorized now, without disclosing payment details; absent when
    /// withdrawn.
    pub configuration_revision: Option<String>,

    /// When that attestation was made.
    pub consent_attested_at: Option<chrono::DateTime<chrono::Utc>>,

    /// Terms set by you rather than confirmed by the customer: who attested that the customer
    /// agreed to automatic charges on them.
    pub consent_attested_by: Option<Actor>,

    /// The wallet's currency (ISO 4217) or credit unit code.
    pub currency: String,

    pub customer_id: CustomerId,

    /// Whether automatic top-up is authorized after this change.
    pub enabled: bool,

    /// Identifies the terms authorized before the change; absent when none were.
    pub previous_configuration_revision: Option<String>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AutoTopUpConsentChangedEventData {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        actor: Actor,
        changed_at: chrono::DateTime<chrono::Utc>,
        currency: impl Into<String>,
        customer_id: impl Into<CustomerId>,
        enabled: bool,
    ) -> Self {
        Self {
            actor,
            changed_at,
            configuration_revision: None,
            consent_attested_at: None,
            consent_attested_by: None,
            currency: currency.into(),
            customer_id: customer_id.into(),
            enabled,
            previous_configuration_revision: None,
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
        let field_6 = fields.required("customer_id")?;
        let field_7 = fields.required("enabled")?;
        let field_8 = fields.optional("previous_configuration_revision")?;
        let rest = fields.rest()?;
        Ok(Self {
            actor: field_0,
            changed_at: field_1,
            configuration_revision: field_2,
            consent_attested_at: field_3,
            consent_attested_by: field_4,
            currency: field_5,
            customer_id: field_6,
            enabled: field_7,
            previous_configuration_revision: field_8,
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
        out.put("customer_id", &self.customer_id)?;
        out.put("enabled", &self.enabled)?;
        crate::models::codec::put_some(
            out,
            "previous_configuration_revision",
            &self.previous_configuration_revision,
        )?;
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
