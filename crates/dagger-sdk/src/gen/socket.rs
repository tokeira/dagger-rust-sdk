//! Generated bindings owned by the GraphQL `Socket` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A Unix or TCP/IP socket that can be mounted into a container, or that a client can connect to."]
#[derive(Clone)]
pub struct Socket {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for Socket {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for Socket {
    fn graphql_type() -> &'static str {
        "Socket"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<Socket> for crate::IdInput<Socket> {
    fn from(value: Socket) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Socket> for crate::IdInput<super::NodeClient> {
    fn from(value: Socket) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl Socket {
    #[doc = "An endpoint that connects to this socket. Add it to a service with Service.withEndpoint.\n\nSelects GraphQL field `asServiceEndpoint` on `Socket`."]
    #[must_use]
    pub fn as_service_endpoint(&self) -> super::ServiceEndpoint {
        let query = self.selection.select("asServiceEndpoint");
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "A unique identifier for this Socket.\n\nSelects GraphQL field `id` on `Socket`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
}
impl super::Node for Socket {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
