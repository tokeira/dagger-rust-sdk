//! Generated bindings owned by the GraphQL `ArtifactChangeKind` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "How an artifact differs between two artifact selections."]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, serde :: Deserialize, serde :: Serialize)]
pub enum ArtifactChangeKind {
    #[doc = "The baseline selection does not have the artifact."]
    #[serde(rename = "ADDED")]
    Added,
    #[doc = "Something the artifact is made from differs from the baseline."]
    #[serde(rename = "MODIFIED")]
    Modified,
    #[doc = "Only the baseline selection has the artifact."]
    #[serde(rename = "REMOVED")]
    Removed,
    #[doc = "The two could not be compared, so the artifact counts as affected."]
    #[serde(rename = "UNCOMPARABLE")]
    Uncomparable,
}
impl crate::__private::ModuleInputCodec for ArtifactChangeKind {
    fn decode_input(
        value: &crate::__private::ModuleJson,
        _context: &crate::__private::ModuleContextBase,
    ) -> Result<Self, crate::__private::DecodeError> {
        crate::__private::decode_string_value(value)
    }
}
impl crate::__private::ModuleOutputCodec for ArtifactChangeKind {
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
