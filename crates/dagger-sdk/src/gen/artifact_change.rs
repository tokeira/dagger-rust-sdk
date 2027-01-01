//! Generated bindings owned by the GraphQL `ArtifactChange` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "One affected or removed artifact from an artifact comparison."]
#[derive(Clone)]
pub struct ArtifactChange {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for ArtifactChange {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for ArtifactChange {
    fn graphql_type() -> &'static str {
        "ArtifactChange"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<ArtifactChange> for crate::IdInput<ArtifactChange> {
    fn from(value: ArtifactChange) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<ArtifactChange> for crate::IdInput<super::NodeClient> {
    fn from(value: ArtifactChange) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl ArtifactChange {
    #[doc = "The artifact from this selection (for MODIFIED, ADDED, UNCOMPARABLE) or from the baseline selection (for REMOVED).\n\nSelects GraphQL field `artifact` on `ArtifactChange`."]
    #[must_use]
    pub fn artifact(&self) -> super::Artifact {
        let query = self.selection.select("artifact");
        super::Artifact {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "A unique identifier for this ArtifactChange.\n\nSelects GraphQL field `id` on `ArtifactChange`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "How this artifact changed relative to the baseline selection.\n\nSelects GraphQL field `kind` on `ArtifactChange`."]
    pub async fn kind(&self) -> Result<super::ArtifactChangeKind, crate::QueryError> {
        let query = self.selection.select("kind");
        query.execute(&self.session).await
    }
    #[doc = "A concise explanation of why this artifact is included in the comparison.\n\nSelects GraphQL field `reason` on `ArtifactChange`."]
    pub async fn reason(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("reason");
        query.execute(&self.session).await
    }
}
impl super::Node for ArtifactChange {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
