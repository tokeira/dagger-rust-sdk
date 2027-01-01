//! Generated bindings owned by the GraphQL `GitHTTPAuthProvider` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A server that supplies credentials for an HTTP or HTTPS Git remote."]
#[derive(Clone)]
pub struct GitHttpAuthProvider {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for GitHttpAuthProvider {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for GitHttpAuthProvider {
    fn graphql_type() -> &'static str {
        "GitHTTPAuthProvider"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<GitHttpAuthProvider> for crate::IdInput<GitHttpAuthProvider> {
    fn from(value: GitHttpAuthProvider) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<GitHttpAuthProvider> for crate::IdInput<super::NodeClient> {
    fn from(value: GitHttpAuthProvider) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl GitHttpAuthProvider {
    #[doc = "A unique identifier for this GitHTTPAuthProvider.\n\nSelects GraphQL field `id` on `GitHTTPAuthProvider`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
}
impl super::Node for GitHttpAuthProvider {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
