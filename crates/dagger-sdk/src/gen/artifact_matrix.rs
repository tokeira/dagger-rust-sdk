//! Generated bindings owned by the GraphQL `ArtifactMatrix` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "Artifacts from the same field of a collection item or module."]
#[derive(Clone)]
pub struct ArtifactMatrix {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for ArtifactMatrix {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for ArtifactMatrix {
    fn graphql_type() -> &'static str {
        "ArtifactMatrix"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<ArtifactMatrix> for crate::IdInput<ArtifactMatrix> {
    fn from(value: ArtifactMatrix) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<ArtifactMatrix> for crate::IdInput<super::NodeClient> {
    fn from(value: ArtifactMatrix) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl ArtifactMatrix {
    #[doc = "The exact number of selected artifacts in this matrix. Resolves collection keys.\n\nSelects GraphQL field `count` on `ArtifactMatrix`."]
    pub async fn count(&self) -> Result<i64, crate::QueryError> {
        let query = self.selection.select("count");
        query.execute(&self.session).await
    }
    #[doc = "The shared description of the selected schema fields, or an empty string if their descriptions differ.\n\nSelects GraphQL field `description` on `ArtifactMatrix`."]
    pub async fn description(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("description");
        query.execute(&self.session).await
    }
    #[doc = "The sorted dimension identifiers for this matrix, including dimensions of empty collections.\n\nSelects GraphQL field `dimensions` on `ArtifactMatrix`."]
    pub async fn dimensions(&self) -> Result<Vec<String>, crate::QueryError> {
        let query = self.selection.select("dimensions");
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this ArtifactMatrix.\n\nSelects GraphQL field `id` on `ArtifactMatrix`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "The full matrix name.\n\nSelects GraphQL field `name` on `ArtifactMatrix`."]
    pub async fn name(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("name");
        query.execute(&self.session).await
    }
}
impl super::Node for ArtifactMatrix {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
