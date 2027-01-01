//! Generated bindings owned by the GraphQL `SocketServer` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "An object whose serve function accepts connections for the lifetime of a socket."]
pub trait SocketServer: Clone + Send + Sync {
    #[doc = "Return a socket that starts this object's serve function on demand.\n\nSelects GraphQL field `asSocket` on `SocketServer`."]
    #[must_use]
    fn as_socket(&self) -> super::Socket;
    #[doc = "Selects GraphQL field `id` on `SocketServer`."]
    fn id(&self)
    -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send;
    #[doc = "Serve connections until the engine stops the server.\n\nSelects GraphQL field `serve` on `SocketServer`."]
    fn serve(
        &self,
        listener: impl Into<crate::IdInput<super::SocketListener>> + Send,
    ) -> impl core::future::Future<Output = Result<(), crate::QueryError>> + Send;
}
#[doc = "Lazy client handle for GraphQL interface `SocketServer`."]
#[derive(Clone)]
pub struct SocketServerClient {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for SocketServerClient {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for SocketServerClient {
    fn graphql_type() -> &'static str {
        "SocketServer"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<SocketServerClient> for crate::IdInput<SocketServerClient> {
    fn from(value: SocketServerClient) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<SocketServerClient> for crate::IdInput<super::NodeClient> {
    fn from(value: SocketServerClient) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl SocketServerClient {
    #[doc = "Return a socket that starts this object's serve function on demand.\n\nSelects GraphQL field `asSocket` on `SocketServer`."]
    #[must_use]
    pub fn as_socket(&self) -> super::Socket {
        let query = self.selection.select("asSocket");
        super::Socket {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Selects GraphQL field `id` on `SocketServer`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Serve connections until the engine stops the server.\n\nSelects GraphQL field `serve` on `SocketServer`."]
    pub async fn serve(
        &self,
        listener: impl Into<crate::IdInput<super::SocketListener>>,
    ) -> Result<(), crate::QueryError> {
        let query = self.selection.select("serve");
        let query = query.arg_id_input("listener", listener.into());
        query.execute_void(&self.session).await
    }
}
impl super::SocketServer for SocketServerClient {
    fn as_socket(&self) -> super::Socket {
        let query = self.selection.select("asSocket");
        super::Socket {
            session: self.session.clone(),
            selection: query,
        }
    }
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
    fn serve(
        &self,
        listener: impl Into<crate::IdInput<super::SocketListener>> + Send,
    ) -> impl core::future::Future<Output = Result<(), crate::QueryError>> + Send {
        let query = self.selection.select("serve");
        let query = query.arg_id_input("listener", listener.into());
        let session = self.session.clone();
        async move { query.execute_void(&session).await }
    }
}
impl super::Node for SocketServerClient {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
