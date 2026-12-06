// this file is @generated
use super::tier_mode::TierMode;

/// The tier a subline prices.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct SubLineTier {
    /// The unit the tier starts at.
    pub first_unit: i64,

    /// The most the tier bills, its flat fee included, in the currency's major unit.
    pub flat_cap: Option<rust_decimal::Decimal>,

    /// The tier's flat fee, billed once the quantity reaches it, in the currency's major unit.
    pub flat_fee: Option<rust_decimal::Decimal>,

    /// Absent for the last tier, which has no upper end.
    pub last_unit: Option<i64>,

    /// How the price reads its tiers.
    pub mode: TierMode,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl SubLineTier {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(first_unit: i64, mode: impl Into<TierMode>) -> Self {
        Self {
            first_unit,
            flat_cap: None,
            flat_fee: None,
            last_unit: None,
            mode: mode.into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for SubLineTier {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("first_unit")?;
        let field_1 = fields.optional("flat_cap")?;
        let field_2 = fields.optional("flat_fee")?;
        let field_3 = fields.optional("last_unit")?;
        let field_4 = fields.required("mode")?;
        let rest = fields.rest()?;
        Ok(Self {
            first_unit: field_0,
            flat_cap: field_1,
            flat_fee: field_2,
            last_unit: field_3,
            mode: field_4,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for SubLineTier {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("first_unit", &self.first_unit)?;
        crate::models::codec::put_some(out, "flat_cap", &self.flat_cap)?;
        crate::models::codec::put_some(out, "flat_fee", &self.flat_fee)?;
        crate::models::codec::put_some(out, "last_unit", &self.last_unit)?;
        out.put("mode", &self.mode)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for SubLineTier {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for SubLineTier {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
