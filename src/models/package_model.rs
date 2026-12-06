// this file is @generated

/// Units sold by packages, a started one billed whole.
#[derive(Clone, Debug, PartialEq)]
pub struct PackageModel {
    /// Per package, a decimal string in the currency's major unit.
    pub package_price: rust_decimal::Decimal,

    /// Units a package holds, 1 or more.
    pub package_size: i64,

    /// `package`: names this variant of `PriceModel`.
    pub r#type: String,

    /// Properties this version of the SDK does not know, sent back as received.
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl PackageModel {
    /// Creates a value from its required fields.
    #[must_use]
    pub fn new(package_price: rust_decimal::Decimal, package_size: i64) -> Self {
        Self {
            package_price,
            package_size,
            r#type: "package".into(),
            extra: serde_json::Map::new(),
        }
    }
}

impl crate::models::codec::Decode for PackageModel {
    fn decode(object: crate::models::codec::Object) -> Result<Self, serde_json::Error> {
        let mut fields = crate::models::codec::Fields::new(object);
        let field_0 = fields.required("package_price")?;
        let field_1 = fields.required("package_size")?;
        let field_2 = fields.required("type")?;
        let rest = fields.rest()?;
        Ok(Self {
            package_price: field_0,
            package_size: field_1,
            r#type: field_2,
            extra: rest,
        })
    }
}

impl crate::models::codec::Encode for PackageModel {
    fn encode(
        &self,
        out: &mut dyn crate::models::codec::Out,
    ) -> Result<(), crate::models::codec::Stop> {
        out.put("package_price", &self.package_price)?;
        out.put("package_size", &self.package_size)?;
        out.put("type", &self.r#type)?;
        crate::models::codec::flatten(out, &self.extra)
    }
}

impl serde::Serialize for PackageModel {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        crate::models::codec::serialize(self, serializer)
    }
}

impl<'de> serde::Deserialize<'de> for PackageModel {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        crate::models::codec::deserialize(deserializer)
    }
}
