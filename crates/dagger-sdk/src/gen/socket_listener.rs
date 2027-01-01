//! Generated bindings owned by the GraphQL `SocketListener` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "The right to serve a socket in this session. Share its socket with clients."]
#[derive(Clone)]
pub struct SocketListener {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for SocketListener {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for SocketListener {
    fn graphql_type() -> &'static str {
        "SocketListener"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<SocketListener> for crate::IdInput<SocketListener> {
    fn from(value: SocketListener) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<SocketListener> for crate::IdInput<super::NodeClient> {
    fn from(value: SocketListener) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl SocketListener {
    #[doc = "A unique identifier for this SocketListener.\n\nSelects GraphQL field `id` on `SocketListener`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "The socket that clients can connect to. It does not grant the right to serve.\n\nSelects GraphQL field `socket` on `SocketListener`."]
    #[must_use]
    pub fn socket(&self) -> super::Socket {
        let query = self.selection.select("socket");
        super::Socket {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Node for SocketListener {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
