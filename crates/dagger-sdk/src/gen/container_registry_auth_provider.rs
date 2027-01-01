//! Generated bindings owned by the GraphQL `ContainerRegistryAuthProvider` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A server that supplies credentials for container registries."]
#[derive(Clone)]
pub struct ContainerRegistryAuthProvider {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for ContainerRegistryAuthProvider {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for ContainerRegistryAuthProvider {
    fn graphql_type() -> &'static str {
        "ContainerRegistryAuthProvider"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<ContainerRegistryAuthProvider> for crate::IdInput<ContainerRegistryAuthProvider> {
    fn from(value: ContainerRegistryAuthProvider) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<ContainerRegistryAuthProvider> for crate::IdInput<super::NodeClient> {
    fn from(value: ContainerRegistryAuthProvider) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl ContainerRegistryAuthProvider {
    #[doc = "A unique identifier for this ContainerRegistryAuthProvider.\n\nSelects GraphQL field `id` on `ContainerRegistryAuthProvider`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
}
impl super::Node for ContainerRegistryAuthProvider {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
