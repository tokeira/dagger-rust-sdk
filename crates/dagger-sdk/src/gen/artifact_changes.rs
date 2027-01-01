//! Generated bindings owned by the GraphQL `ArtifactChanges` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "The result of comparing two artifact selections."]
#[derive(Clone)]
pub struct ArtifactChanges {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for ArtifactChanges {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for ArtifactChanges {
    fn graphql_type() -> &'static str {
        "ArtifactChanges"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<ArtifactChanges> for crate::IdInput<ArtifactChanges> {
    fn from(value: ArtifactChanges) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<ArtifactChanges> for crate::IdInput<super::NodeClient> {
    fn from(value: ArtifactChanges) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl ArtifactChanges {
    #[doc = "Artifacts in this selection that are modified, added, or could not be compared. Evaluated values run in this selection's workspace.\n\nSelects GraphQL field `affected` on `ArtifactChanges`."]
    #[must_use]
    pub fn affected(&self) -> super::Artifacts {
        let query = self.selection.select("affected");
        super::Artifacts {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Number of artifacts in this selection that are modified, added, or uncomparable.\n\nSelects GraphQL field `affectedCount` on `ArtifactChanges`."]
    pub async fn affected_count(&self) -> Result<i64, crate::QueryError> {
        let query = self.selection.select("affectedCount");
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this ArtifactChanges.\n\nSelects GraphQL field `id` on `ArtifactChanges`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Detailed entries for every affected and removed artifact, in selection order.\n\nSelects GraphQL field `items` on `ArtifactChanges`."]
    pub async fn items(&self) -> Result<Vec<super::ArtifactChange>, crate::QueryError> {
        let query = self.selection.select("items");
        let query = query.select("id");
        query
            .execute_reentry::<super::ArtifactChange, Vec<crate::Id>>(
                &self.session,
                "ArtifactChange",
            )
            .await
    }
    #[doc = "Artifacts present in the baseline selection that are absent from this selection, excluding modules that failed to load in this selection.\n\nSelects GraphQL field `removed` on `ArtifactChanges`."]
    #[must_use]
    pub fn removed(&self) -> super::Artifacts {
        let query = self.selection.select("removed");
        super::Artifacts {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Number of artifacts removed from the baseline selection.\n\nSelects GraphQL field `removedCount` on `ArtifactChanges`."]
    pub async fn removed_count(&self) -> Result<i64, crate::QueryError> {
        let query = self.selection.select("removedCount");
        query.execute(&self.session).await
    }
    #[doc = "Number of artifacts in this selection whose inputs match the baseline.\n\nSelects GraphQL field `unchangedCount` on `ArtifactChanges`."]
    pub async fn unchanged_count(&self) -> Result<i64, crate::QueryError> {
        let query = self.selection.select("unchangedCount");
        query.execute(&self.session).await
    }
}
impl super::Node for ArtifactChanges {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
