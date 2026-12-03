// this file is @generated

#[derive(Clone, Debug, PartialEq)]
pub struct RecordInvoicePaymentRequest {
    /// The positive amount received, in minor units of the invoice currency (e.g. cents).
    pub amount: i64,

    /// When the payment was received, at most a day ahead. Defaults to the current time.
    pub paid_at: Option<Option<chrono::DateTime<chrono::Utc>>>,

    /// Reference for the external payment, such as a bank transfer ID.
    pub reference: Option<Option<String>>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RecordInvoicePaymentRequest {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            paid_at: None,
            reference: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `paid_at`.
    #[must_use]
    pub fn paid_at(mut self, paid_at: impl Into<chrono::DateTime<chrono::Utc>>) -> Self {
        self.paid_at = Some(Some(paid_at.into()));
        self
    }

    /// Sends `paid_at` as `null`, clearing it.
    #[must_use]
    pub fn clear_paid_at(mut self) -> Self {
        self.paid_at = Some(None);
        self
    }

    /// Sets `reference`.
    #[must_use]
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(Some(reference.into()));
        self
    }

    /// Sends `reference` as `null`, clearing it.
    #[must_use]
    pub fn clear_reference(mut self) -> Self {
        self.reference = Some(None);
        self
    }
}

impl crate::models::codec::Decode for RecordInvoicePaymentRequest {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("amount")?;
        let field_1 = fields.nullable("paid_at")?;
        let field_2 = fields.nullable("reference")?;
        let rest = fields.rest()?;
        Ok(Self {
            amount: field_0,
            paid_at: field_1,
            reference: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RecordInvoicePaymentRequest {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("amount", &self.amount)?;
        crate::models::codec::put_some(out, "paid_at", &self.paid_at)?;
        crate::models::codec::put_some(out, "reference", &self.reference)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RecordInvoicePaymentRequest {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RecordInvoicePaymentRequest {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
