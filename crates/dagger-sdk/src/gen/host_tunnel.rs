//! Generated bindings owned by the GraphQL `HostTunnel` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "The TCP endpoints of a service, available on the host of the client."]
#[derive(Clone)]
pub struct HostTunnel {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for HostTunnel {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for HostTunnel {
    fn graphql_type() -> &'static str {
        "HostTunnel"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<HostTunnel> for crate::IdInput<HostTunnel> {
    fn from(value: HostTunnel) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<HostTunnel> for crate::IdInput<super::NodeClient> {
    fn from(value: HostTunnel) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl HostTunnel {
    #[doc = "The local address of an endpoint, for example \"127.0.0.1:54112\", even when the tunnel listens on all interfaces. This starts the tunnel if needed.\n\nSelects GraphQL field `address` on `HostTunnel`."]
    pub async fn address(&self, endpoint: impl Into<String>) -> Result<String, crate::QueryError> {
        let query = self.selection.select("address");
        let query = query.arg("endpoint", endpoint.into());
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this HostTunnel.\n\nSelects GraphQL field `id` on `HostTunnel`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Start the tunnel.\n\nSelects GraphQL field `start` on `HostTunnel`."]
    pub async fn start(&self) -> Result<super::HostTunnel, crate::QueryError> {
        let query = self.selection.select("start");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::HostTunnel>(
            &self.session,
            id,
            "HostTunnel",
        ))
    }
    #[doc = "Stop the tunnel.\n\nSelects GraphQL field `stop` on `HostTunnel`."]
    pub async fn stop(&self) -> Result<(), crate::QueryError> {
        let query = self.selection.select("stop");
        query.execute_void(&self.session).await
    }
}
impl super::Node for HostTunnel {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
