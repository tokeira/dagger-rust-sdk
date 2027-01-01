//! Generated bindings owned by the GraphQL `Bytes` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "Arbitrary binary data, represented as a base64-encoded string."]
#[derive(Clone, Debug, Eq, Hash, PartialEq, serde :: Deserialize, serde :: Serialize)]
#[serde(transparent)]
pub struct Bytes(
    #[doc = r" Exact string retained for GraphQL request and response encoding."] pub String,
);
impl From<String> for Bytes {
    fn from(value: String) -> Self {
        Self(value)
    }
}
impl From<&str> for Bytes {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}
impl crate::__private::ModuleInputCodec for Bytes {
    fn decode_input(
        value: &crate::__private::ModuleJson,
        _context: &crate::__private::ModuleContextBase,
    ) -> Result<Self, crate::__private::DecodeError> {
        crate::__private::decode_string_value(value)
    }
}
impl crate::__private::ModuleOutputCodec for Bytes {
    fn encode_output<'a>(
        self,
        _context: &'a crate::__private::ModuleContextBase,
    ) -> crate::__private::ModuleBoxFuture<
        'a,
        Result<crate::__private::ModuleJson, crate::__private::EncodeError>,
    >
    where
        Self: 'a,
    {
        crate::__private::encode_string_value(self)
    }
}
