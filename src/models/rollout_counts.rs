// this file is @generated

/// How many of its subscriptions stand where.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct RolloutCounts {
    pub applied: i64,

    pub blocked: i64,

    pub changed: i64,

    pub failed: i64,

    pub left_out: i64,

    pub notices_sent: i64,

    /// Being prepared, on its current settings.
    pub preparing: i64,

    pub ready: i64,

    pub sales_led: i64,

    pub self_serve: i64,

    pub superseded: i64,

    /// Ready, waiting for their owner's decision.
    pub to_review: i64,

    pub total: i64,

    pub withdrawn: i64,

    pub written: i64,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl RolloutCounts {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(
        applied: i64,
        blocked: i64,
        changed: i64,
        failed: i64,
        left_out: i64,
        notices_sent: i64,
        preparing: i64,
        ready: i64,
        sales_led: i64,
        self_serve: i64,
        superseded: i64,
        to_review: i64,
        total: i64,
        withdrawn: i64,
        written: i64,
    ) -> Self {
        Self {
            applied,
            blocked,
            changed,
            failed,
            left_out,
            notices_sent,
            preparing,
            ready,
            sales_led,
            self_serve,
            superseded,
            to_review,
            total,
            withdrawn,
            written,
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for RolloutCounts {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("applied")?;
        let field_1 = fields.required("blocked")?;
        let field_2 = fields.required("changed")?;
        let field_3 = fields.required("failed")?;
        let field_4 = fields.required("left_out")?;
        let field_5 = fields.required("notices_sent")?;
        let field_6 = fields.required("preparing")?;
        let field_7 = fields.required("ready")?;
        let field_8 = fields.required("sales_led")?;
        let field_9 = fields.required("self_serve")?;
        let field_10 = fields.required("superseded")?;
        let field_11 = fields.required("to_review")?;
        let field_12 = fields.required("total")?;
        let field_13 = fields.required("withdrawn")?;
        let field_14 = fields.required("written")?;
        let rest = fields.rest()?;
        Ok(Self {
            applied: field_0,
            blocked: field_1,
            changed: field_2,
            failed: field_3,
            left_out: field_4,
            notices_sent: field_5,
            preparing: field_6,
            ready: field_7,
            sales_led: field_8,
            self_serve: field_9,
            superseded: field_10,
            to_review: field_11,
            total: field_12,
            withdrawn: field_13,
            written: field_14,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for RolloutCounts {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("applied", &self.applied)?;
        out.put("blocked", &self.blocked)?;
        out.put("changed", &self.changed)?;
        out.put("failed", &self.failed)?;
        out.put("left_out", &self.left_out)?;
        out.put("notices_sent", &self.notices_sent)?;
        out.put("preparing", &self.preparing)?;
        out.put("ready", &self.ready)?;
        out.put("sales_led", &self.sales_led)?;
        out.put("self_serve", &self.self_serve)?;
        out.put("superseded", &self.superseded)?;
        out.put("to_review", &self.to_review)?;
        out.put("total", &self.total)?;
        out.put("withdrawn", &self.withdrawn)?;
        out.put("written", &self.written)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for RolloutCounts {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for RolloutCounts {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
