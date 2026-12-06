// this file is @generated

/// A step of the customer's way to its first payment.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct AdoptionMilestone {
    /// False when the step cannot apply to the customer (no quote, no seats…): it is skipped.
    pub applicable: bool,

    /// A built-in (`FIRST_INVOICE_PAID`) or one of yours by its code.
    pub code: String,

    /// `built_in`, `usage` or `reported`.
    pub kind: String,

    pub name: String,

    /// When it was first reached; absent when it was not.
    pub occurred_at: Option<String>,

    /// Recorded, but not one of the steps of your adoption definition.
    pub outside_definition: bool,

    /// Missing it stops the customer there.
    pub required: bool,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl AdoptionMilestone {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applicable: bool,
        code: impl Into<String>,
        kind: impl Into<String>,
        name: impl Into<String>,
        outside_definition: bool,
        required: bool,
    ) -> Self {
        Self {
            applicable,
            code: code.into(),
            kind: kind.into(),
            name: name.into(),
            occurred_at: None,
            outside_definition,
            required,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for AdoptionMilestone {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applicable")?;
        let field_1 = fields.required("code")?;
        let field_2 = fields.required("kind")?;
        let field_3 = fields.required("name")?;
        let field_4 = fields.optional("occurred_at")?;
        let field_5 = fields.required("outside_definition")?;
        let field_6 = fields.required("required")?;
        let rest = fields.rest()?;
        Ok(Self {
            applicable: field_0,
            code: field_1,
            kind: field_2,
            name: field_3,
            occurred_at: field_4,
            outside_definition: field_5,
            required: field_6,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for AdoptionMilestone {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applicable", &self.applicable)?;
        out.put("code", &self.code)?;
        out.put("kind", &self.kind)?;
        out.put("name", &self.name)?;
        crate::models::codec::put_some(out, "occurred_at", &self.occurred_at)?;
        out.put("outside_definition", &self.outside_definition)?;
        out.put("required", &self.required)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for AdoptionMilestone {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for AdoptionMilestone {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
