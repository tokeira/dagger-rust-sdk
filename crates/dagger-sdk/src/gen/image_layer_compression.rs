//! Generated bindings owned by the GraphQL `ImageLayerCompression` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "Compression algorithm to use for image layers."]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde :: Deserialize, serde :: Serialize)]
pub enum ImageLayerCompression {
    #[doc = "GraphQL enum value `ESTARGZ`."]
    #[serde(rename = "ESTARGZ")]
    Estargz,
    #[doc = "GraphQL enum value `GZIP`."]
    #[serde(rename = "GZIP")]
    Gzip,
    #[doc = "GraphQL enum value `UNCOMPRESSED`."]
    #[serde(rename = "UNCOMPRESSED")]
    Uncompressed,
    #[doc = "GraphQL enum value `ZSTD`."]
    #[serde(rename = "ZSTD")]
    Zstd,
}
impl crate::__private::ModuleInputCodec for ImageLayerCompression {
    fn decode_input(
        value: &crate::__private::ModuleJson,
        _context: &crate::__private::ModuleContextBase,
    ) -> Result<Self, crate::__private::DecodeError> {
        crate::__private::decode_string_value(value)
    }
}
impl crate::__private::ModuleOutputCodec for ImageLayerCompression {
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
