//! Generated bindings owned by the GraphQL `Service` type.
// @generated {"format":"dagger-rust-client-v1","ownership":"dagger-codegen","schema_digest":"sha256:994716ef816fdaac0a2844bf4761d5df9659df3c36c6f750924242aaed986f78","target_revision":"ac669653c462624f8d14a656e209b40791fba451"}
#[doc = "A set of named endpoints with one lifecycle. The service starts when a client needs one of its endpoints, and stops when no client needs it."]
#[derive(Clone)]
pub struct Service {
    pub(crate) session: crate::lifecycle::SessionHandle,
    pub(crate) selection: crate::query::Selection,
}
#[doc = "Owned optional arguments for GraphQL operation `Service.ports`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ServicePortsOpts {
    #[doc = "Return only container ports declared before startup. Other service types return an empty list.\n\n`None` omits GraphQL field `declared` and preserves engine default `Boolean(false)`."]
    pub declared: Option<bool>,
}
impl ServicePortsOpts {
    #[doc = "Sets GraphQL argument `declared` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_declared(mut self, value: bool) -> Self {
        self.declared = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Service.stop`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ServiceStopOpts {
    #[doc = "Immediately kill the service without waiting for a graceful exit\n\n`None` omits GraphQL field `kill` and preserves engine default `Boolean(false)`."]
    pub kill: Option<bool>,
}
impl ServiceStopOpts {
    #[doc = "Sets GraphQL argument `kill` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_kill(mut self, value: bool) -> Self {
        self.kill = Some(value);
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Service.terminal`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ServiceTerminalOpts {
    #[doc = "`None` omits GraphQL field `cmd` and preserves engine default `List(\\[\\])`."]
    pub cmd: Option<Vec<String>>,
}
impl ServiceTerminalOpts {
    #[doc = "Sets GraphQL argument `cmd` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_cmd(mut self, value: Vec<impl Into<String>>) -> Self {
        self.cmd = Some(value.into_iter().map(Into::into).collect());
        self
    }
}
#[doc = "Owned optional arguments for GraphQL operation `Service.up`; reuse does not mutate caller state."]
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
pub struct ServiceUpOpts {
    #[doc = "List of frontend/backend port mappings to forward.\n\nFrontend is the port accepting traffic on the host, backend is the service port.\n\n`None` omits GraphQL field `ports` and preserves engine default `List(\\[\\])`."]
    pub ports: Option<Vec<super::PortForward>>,
    #[doc = "Bind each tunnel port to a random port on the host.\n\n`None` omits GraphQL field `random` and preserves engine default `Boolean(false)`."]
    pub random: Option<bool>,
    #[doc = "Listen on all host interfaces (0.0.0.0). Other machines can then connect to the forwarded ports.\n\n`None` omits GraphQL field `allInterfaces` and preserves engine default `Boolean(false)`."]
    pub all_interfaces: Option<bool>,
}
impl ServiceUpOpts {
    #[doc = "Sets GraphQL argument `ports` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_ports(mut self, value: Vec<super::PortForward>) -> Self {
        self.ports = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `random` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_random(mut self, value: bool) -> Self {
        self.random = Some(value);
        self
    }
    #[doc = "Sets GraphQL argument `allInterfaces` to a concrete value instead of omitting it."]
    #[must_use]
    pub fn with_all_interfaces(mut self, value: bool) -> Self {
        self.all_interfaces = Some(value);
        self
    }
}
impl crate::IntoID<crate::Id> for Service {
    fn into_id(
        self,
    ) -> core::pin::Pin<
        Box<dyn core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send>,
    > {
        Box::pin(async move { self.id().await })
    }
}
impl crate::loadable::private::Sealed for Service {
    fn graphql_type() -> &'static str {
        "Service"
    }
    fn from_query(
        session: crate::lifecycle::SessionHandle,
        selection: crate::query::Selection,
    ) -> Self {
        Self { session, selection }
    }
}
impl From<Service> for crate::IdInput<Service> {
    fn from(value: Service) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Service> for crate::IdInput<super::NodeClient> {
    fn from(value: Service) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl From<Service> for crate::IdInput<super::SyncerClient> {
    fn from(value: Service) -> Self {
        crate::IdInput::lazy(value)
    }
}
impl Service {
    #[doc = "The endpoint with this name.\n\nSelects GraphQL field `endpointByName` on `Service`."]
    #[must_use]
    pub fn endpoint_by_name(&self, name: impl Into<String>) -> super::ServiceEndpoint {
        let query = self.selection.select("endpointByName");
        let query = query.arg("name", name.into());
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The endpoint with this Unix socket binding path. Fails if no endpoint or more than one endpoint matches.\n\nSelects GraphQL field `endpointByPath` on `Service`."]
    #[must_use]
    pub fn endpoint_by_path(&self, path: impl Into<String>) -> super::ServiceEndpoint {
        let query = self.selection.select("endpointByPath");
        let query = query.arg("path", path.into());
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The endpoint with this TCP binding port. Fails if no endpoint or more than one endpoint matches.\n\nSelects GraphQL field `endpointByPort` on `Service`."]
    #[must_use]
    pub fn endpoint_by_port(&self, port: i64) -> super::ServiceEndpoint {
        let query = self.selection.select("endpointByPort");
        let query = query.arg("port", port);
        super::ServiceEndpoint {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "The names of the endpoints.\n\nSelects GraphQL field `endpoints` on `Service`."]
    pub async fn endpoints(&self) -> Result<Vec<String>, crate::QueryError> {
        let query = self.selection.select("endpoints");
        query.execute(&self.session).await
    }
    #[doc = "Retrieves a hostname which can be used by clients to reach this container.\n\nSelects GraphQL field `hostname` on `Service`."]
    pub async fn hostname(&self) -> Result<String, crate::QueryError> {
        let query = self.selection.select("hostname");
        query.execute(&self.session).await
    }
    #[doc = "A unique identifier for this Service.\n\nSelects GraphQL field `id` on `Service`."]
    pub async fn id(&self) -> Result<crate::Id, crate::QueryError> {
        let query = self.selection.select("id");
        query.execute(&self.session).await
    }
    #[doc = "Retrieves the list of ports provided by the service.\n\nSelects GraphQL field `ports` on `Service`."]
    pub async fn ports(&self) -> Result<Vec<super::Port>, crate::QueryError> {
        let query = self.selection.select("ports");
        let query = query.select("id");
        query
            .execute_reentry::<super::Port, Vec<crate::Id>>(&self.session, "Port")
            .await
    }
    #[doc = "Executes GraphQL operation `ports` with a borrowed, reusable `ServicePortsOpts` value."]
    pub async fn ports_opts(
        &self,
        opts: &ServicePortsOpts,
    ) -> Result<Vec<super::Port>, crate::QueryError> {
        let query = self.selection.select("ports");
        let query = if let Some(value) = &opts.declared {
            query.arg("declared", value)
        } else {
            query
        };
        let query = query.select("id");
        query
            .execute_reentry::<super::Port, Vec<crate::Id>>(&self.session, "Port")
            .await
    }
    #[doc = "Start the service and wait for its health checks to succeed.\n\nServices bound to a Container do not need to be manually started.\n\nSelects GraphQL field `start` on `Service`."]
    pub async fn start(&self) -> Result<super::Service, crate::QueryError> {
        let query = self.selection.select("start");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::Service>(
            &self.session,
            id,
            "Service",
        ))
    }
    #[doc = "Stop the service.\n\nSelects GraphQL field `stop` on `Service`."]
    pub async fn stop(&self) -> Result<super::Service, crate::QueryError> {
        let query = self.selection.select("stop");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::Service>(
            &self.session,
            id,
            "Service",
        ))
    }
    #[doc = "Executes GraphQL operation `stop` with a borrowed, reusable `ServiceStopOpts` value."]
    pub async fn stop_opts(
        &self,
        opts: &ServiceStopOpts,
    ) -> Result<super::Service, crate::QueryError> {
        let query = self.selection.select("stop");
        let query = if let Some(value) = &opts.kill {
            query.arg("kill", value)
        } else {
            query
        };
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::Service>(
            &self.session,
            id,
            "Service",
        ))
    }
    #[doc = "Forces evaluation of the pipeline in the engine.\n\nSelects GraphQL field `sync` on `Service`."]
    pub async fn sync(&self) -> Result<super::Service, crate::QueryError> {
        let query = self.selection.select("sync");
        let id: crate::Id = query.execute(&self.session).await?;
        Ok(crate::query::reenter::<super::Service>(
            &self.session,
            id,
            "Service",
        ))
    }
    #[doc = "Selects GraphQL field `terminal` on `Service`."]
    #[must_use]
    pub fn terminal(&self) -> super::Service {
        let query = self.selection.select("terminal");
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Executes GraphQL operation `terminal` with a borrowed, reusable `ServiceTerminalOpts` value."]
    #[must_use]
    pub fn terminal_opts(&self, opts: &ServiceTerminalOpts) -> super::Service {
        let query = self.selection.select("terminal");
        let query = if let Some(value) = &opts.cmd {
            query.arg("cmd", value)
        } else {
            query
        };
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Creates a tunnel that forwards traffic from the caller's network to this service.\n\nSelects GraphQL field `up` on `Service`."]
    pub async fn up(&self) -> Result<(), crate::QueryError> {
        let query = self.selection.select("up");
        query.execute_void(&self.session).await
    }
    #[doc = "Executes GraphQL operation `up` with a borrowed, reusable `ServiceUpOpts` value."]
    pub async fn up_opts(&self, opts: &ServiceUpOpts) -> Result<(), crate::QueryError> {
        let query = self.selection.select("up");
        let query = if let Some(value) = &opts.ports {
            query.arg("ports", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.random {
            query.arg("random", value)
        } else {
            query
        };
        let query = if let Some(value) = &opts.all_interfaces {
            query.arg("allInterfaces", value)
        } else {
            query
        };
        query.execute_void(&self.session).await
    }
    #[doc = "Add an endpoint, or replace the endpoint with this name.\n\nThe endpoint keeps its backend: services that share endpoints of one container start that container one time.\n\nSelects GraphQL field `withEndpoint` on `Service`."]
    #[must_use]
    pub fn with_endpoint(
        &self,
        name: impl Into<String>,
        endpoint: impl Into<crate::IdInput<super::ServiceEndpoint>>,
    ) -> super::Service {
        let query = self.selection.select("withEndpoint");
        let query = query.arg("name", name.into());
        let query = query.arg_id_input("endpoint", endpoint.into());
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Rename an endpoint. The new name must not belong to another endpoint.\n\nSelects GraphQL field `withEndpointName` on `Service`."]
    #[must_use]
    pub fn with_endpoint_name(
        &self,
        old_name: impl Into<String>,
        new_name: impl Into<String>,
    ) -> super::Service {
        let query = self.selection.select("withEndpointName");
        let query = query.arg("oldName", old_name.into());
        let query = query.arg("newName", new_name.into());
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Configures a hostname which can be used by clients within the session to reach this container.\n\nSelects GraphQL field `withHostname` on `Service`."]
    #[must_use]
    pub fn with_hostname(&self, hostname: impl Into<String>) -> super::Service {
        let query = self.selection.select("withHostname");
        let query = query.arg("hostname", hostname.into());
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Set the TCP binding port of an existing endpoint. The server port stays the same.\n\nSelects GraphQL field `withTcpPort` on `Service`."]
    #[must_use]
    pub fn with_tcp_port(&self, name: impl Into<String>, port: i64) -> super::Service {
        let query = self.selection.select("withTcpPort");
        let query = query.arg("name", name.into());
        let query = query.arg("port", port);
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
    #[doc = "Remove the endpoint with this name.\n\nSelects GraphQL field `withoutEndpoint` on `Service`."]
    #[must_use]
    pub fn without_endpoint(&self, name: impl Into<String>) -> super::Service {
        let query = self.selection.select("withoutEndpoint");
        let query = query.arg("name", name.into());
        super::Service {
            session: self.session.clone(),
            selection: query,
        }
    }
}
impl super::Node for Service {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
}
impl super::Syncer for Service {
    fn id(
        &self,
    ) -> impl core::future::Future<Output = Result<crate::Id, crate::QueryError>> + Send {
        let query = self.selection.select("id");
        let session = self.session.clone();
        async move { query.execute(&session).await }
    }
    fn sync(
        &self,
    ) -> impl core::future::Future<Output = Result<super::SyncerClient, crate::QueryError>> + Send
    {
        let query = self.selection.select("sync");
        let session = self.session.clone();
        async move {
            let id: crate::Id = query.execute(&session).await?;
            Ok(crate::query::reenter::<super::SyncerClient>(
                &session, id, "Syncer",
            ))
        }
    }
}
