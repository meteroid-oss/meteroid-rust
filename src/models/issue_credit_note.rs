// this file is @generated
use super::{
    credit_note_type::CreditNoteType, credited_line::CreditedLine, issued_status::IssuedStatus,
    refund_input::RefundInput,
};

/// A credit note an operator issues against a finalized invoice.
#[derive(Clone, Debug, PartialEq)]
pub struct IssueCreditNote {
    /// True when it corrects what was billed (days refunded by hand): counted like the notes
    /// Meteroid issues for changes, so no later change gives it back again; it reads
    /// `origin: correction`. False (by default), a goodwill credit, `origin: manual`, which caps
    /// what a later change takes back.
    pub correction: Option<bool>,

    /// Validated against the tenant's credit note custom property definitions.
    pub custom_properties: Option<Option<std::collections::HashMap<String, serde_json::Value>>>,

    /// The invoice credited, by id.
    pub invoice: String,

    /// The lines credited; none: every line of the invoice in full.
    pub lines: Option<Vec<CreditedLine>>,

    /// A note printed on it.
    pub memo: Option<Option<String>>,

    /// Why it is issued.
    pub reason: Option<Option<String>>,

    /// With `type: refund` and `status: finalized`: the note's `refunded` amount given back as
    /// it is issued. Without it, no money moves (`refund_status: not_started`) until it is
    /// refunded from the dashboard.
    pub refund: Option<Option<RefundInput>>,

    /// `finalized` by default.
    pub status: Option<IssuedStatus>,

    /// How the credit goes back: to the customer's balance (by default), refunded, or the
    /// invoice's debt cancelled.
    pub r#type: Option<CreditNoteType>,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl IssueCreditNote {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(invoice: impl Into<String>) -> Self {
        Self {
            correction: None,
            custom_properties: None,
            invoice: invoice.into(),
            lines: None,
            memo: None,
            reason: None,
            refund: None,
            status: None,
            r#type: None,
            extra: serde_json::Map::new(),
        }
    }

    /// Sets `correction`.
    #[must_use]
    pub fn correction(mut self, correction: impl Into<bool>) -> Self {
        self.correction = Some(correction.into());
        self
    }

    /// Sets `custom_properties`.
    #[must_use]
    pub fn custom_properties(
        mut self,
        custom_properties: impl Into<std::collections::HashMap<String, serde_json::Value>>,
    ) -> Self {
        self.custom_properties = Some(Some(custom_properties.into()));
        self
    }

    /// Sends `custom_properties` as `null`, clearing it.
    #[must_use]
    pub fn clear_custom_properties(mut self) -> Self {
        self.custom_properties = Some(None);
        self
    }

    /// Sets `lines`.
    #[must_use]
    pub fn lines(mut self, lines: impl Into<Vec<CreditedLine>>) -> Self {
        self.lines = Some(lines.into());
        self
    }

    /// Sets `memo`.
    #[must_use]
    pub fn memo(mut self, memo: impl Into<String>) -> Self {
        self.memo = Some(Some(memo.into()));
        self
    }

    /// Sends `memo` as `null`, clearing it.
    #[must_use]
    pub fn clear_memo(mut self) -> Self {
        self.memo = Some(None);
        self
    }

    /// Sets `reason`.
    #[must_use]
    pub fn reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Some(Some(reason.into()));
        self
    }

    /// Sends `reason` as `null`, clearing it.
    #[must_use]
    pub fn clear_reason(mut self) -> Self {
        self.reason = Some(None);
        self
    }

    /// Sets `refund`.
    #[must_use]
    pub fn refund(mut self, refund: impl Into<RefundInput>) -> Self {
        self.refund = Some(Some(refund.into()));
        self
    }

    /// Sends `refund` as `null`, clearing it.
    #[must_use]
    pub fn clear_refund(mut self) -> Self {
        self.refund = Some(None);
        self
    }

    /// Sets `status`.
    #[must_use]
    pub fn status(mut self, status: impl Into<IssuedStatus>) -> Self {
        self.status = Some(status.into());
        self
    }

    /// Sets `type`.
    #[must_use]
    pub fn r#type(mut self, r#type: impl Into<CreditNoteType>) -> Self {
        self.r#type = Some(r#type.into());
        self
    }
}

impl crate::models::codec::Decode for IssueCreditNote {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.optional("correction")?;
        let field_1 = fields.nullable("custom_properties")?;
        let field_2 = fields.required("invoice")?;
        let field_3 = fields.optional("lines")?;
        let field_4 = fields.nullable("memo")?;
        let field_5 = fields.nullable("reason")?;
        let field_6 = fields.nullable("refund")?;
        let field_7 = fields.optional("status")?;
        let field_8 = fields.optional("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            correction: field_0,
            custom_properties: field_1,
            invoice: field_2,
            lines: field_3,
            memo: field_4,
            reason: field_5,
            refund: field_6,
            status: field_7,
            r#type: field_8,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for IssueCreditNote {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        crate::models::codec::put_some(out, "correction", &self.correction)?;
        crate::models::codec::put_some(out, "custom_properties", &self.custom_properties)?;
        out.put("invoice", &self.invoice)?;
        crate::models::codec::put_some(out, "lines", &self.lines)?;
        crate::models::codec::put_some(out, "memo", &self.memo)?;
        crate::models::codec::put_some(out, "reason", &self.reason)?;
        crate::models::codec::put_some(out, "refund", &self.refund)?;
        crate::models::codec::put_some(out, "status", &self.status)?;
        crate::models::codec::put_some(out, "type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for IssueCreditNote {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for IssueCreditNote {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
