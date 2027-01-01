//! Generated bindings owned by the GraphQL `ServiceEndpoint` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "One way to connect to a service: a port, a unix socket, a stdio server, or any socket. A backend serves it, and a binding puts it in a network."]
#[derive(Clone)]
pub struct ServiceEndpoint {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
impl crate::IntoID<crate::Id> for ServiceEndpoint {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for ServiceEndpoint {
    fn graphql_type() -> &'static str {
        "ServiceEndpoint"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<ServiceEndpoint> for crate::IdInput<ServiceEndpoint> {
    fn from(value: ServiceEndpoint) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<ServiceEndpoint> for crate::IdInput<super::NodeClient> {
    fn from(value: ServiceEndpoint) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl ServiceEndpoint {
    #[doc = "The IANA service name of the protocol, for example \"http\". It gives the URL scheme and the default TCP port.\n\nSelects GraphQL field `appProtocol` on `ServiceEndpoint`."]
    pub async fn app_protocol(&self) -> Result<Option<String>, crate::QueryError> {
        let query = self.selection.select("appProtocol");
        query.execute(&self.session).await
    }
    #[doc = "How a binding can forward the endpoint. Default: ANY_PROTOCOL. A UDP port is always IP.\n\nSelects GraphQL field `forwardLevel` on `ServiceEndpoint`."]
    pub async fn forward_level(&self) -> Result<super::ForwardLevel, crate::QueryError> {
        let query = self.selection.select("forwardLevel");
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this ServiceEndpoint.\n\nSelects GraphQL field `id` on `ServiceEndpoint`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "The socket of the endpoint. Connect to it from native code, or mount it with Container.withUnixSocket.\n\nIt fails at the forward level IP.\n\nSelects GraphQL field `socket` on `ServiceEndpoint`."]
    #[must_use]
    pub fn socket(&self) -> super::Socket {
        let query = self.selection.select("socket");
        super::Socket {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The port of a TCP binding. 0 is a random port. Null is no TCP binding.\n\nDefault: the port of the server, or the port of appProtocol.\n\nSelects GraphQL field `tcpPort` on `ServiceEndpoint`."]
    pub async fn tcp_port(&self) -> Result<Option<i64>, crate::QueryError> {
        let query = self.selection.select("tcpPort");
        query.execute(&self.session).await
    }
    #[doc = "The path of a unix socket binding. Null is no unix socket binding.\n\nDefault: the path of the server, for a unix socket.\n\nSelects GraphQL field `unixPath` on `ServiceEndpoint`."]
    pub async fn unix_path(&self) -> Result<Option<String>, crate::QueryError> {
        let query = self.selection.select("unixPath");
        query.execute(&self.session).await
    }
    #[doc = "Set the IANA service name of the protocol.\n\nSelects GraphQL field `withAppProtocol` on `ServiceEndpoint`."]
    #[must_use]
    pub fn with_app_protocol(&self, protocol: impl Into<String>) -> super::ServiceEndpoint {
        let query = self.selection.select("withAppProtocol");
        let query = query.arg("protocol", protocol.into());
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Set how a binding can forward the endpoint. A setting that breaks the level fails.\n\nSelects GraphQL field `withForwardLevel` on `ServiceEndpoint`."]
    #[must_use]
    pub fn with_forward_level(&self, level: super::ForwardLevel) -> super::ServiceEndpoint {
        let query = self.selection.select("withForwardLevel");
        let query = query.arg("level", level);
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Set the port of a TCP binding.\n\nSelects GraphQL field `withTcpPort` on `ServiceEndpoint`."]
    #[must_use]
    pub fn with_tcp_port(&self, port: i64) -> super::ServiceEndpoint {
        let query = self.selection.select("withTcpPort");
        let query = query.arg("port", port);
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Set the path of a unix socket binding.\n\nSelects GraphQL field `withUnixPath` on `ServiceEndpoint`."]
    #[must_use]
    pub fn with_unix_path(&self, path: impl Into<String>) -> super::ServiceEndpoint {
        let query = self.selection.select("withUnixPath");
        let query = query.arg("path", path.into());
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Remove the TCP binding.\n\nSelects GraphQL field `withoutTcpPort` on `ServiceEndpoint`."]
    #[must_use]
    pub fn without_tcp_port(&self) -> super::ServiceEndpoint {
        let query = self.selection.select("withoutTcpPort");
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Remove the unix socket binding.\n\nSelects GraphQL field `withoutUnixPath` on `ServiceEndpoint`."]
    #[must_use]
    pub fn without_unix_path(&self) -> super::ServiceEndpoint {
        let query = self.selection.select("withoutUnixPath");
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Node for ServiceEndpoint {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
