//! Byte streams on the session port, beside GraphQL.
//!
//! The engine serves gRPC on the port and with the token it serves GraphQL on. This module
//! owns that second protocol: it opens calls to the engine, keeps the one reversed
//! connection on which the engine calls this process, and ends both when the session
//! closes. gRPC types stay inside the crate; `socket` is the public surface.
//!
//! Every call has a TCP connection of its own, where the Go SDK shares one. Go cancels a
//! call at any moment. Here the HTTP library resets a call only once it can send again, so
//! on a shared connection, giving up on a peer that stopped reading would leave the call,
//! and the process it reaches, running. Severing the call's own connection always ends it.

mod protocol;
mod registration;
mod reverse;

use std::future;
use std::io;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use futures::future::BoxFuture;
use futures::{FutureExt, Stream};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioIo;
use prost::Message;
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpStream;
use tokio::sync::{Mutex, oneshot, watch};
use tonic::codegen::Service;
use tonic::codegen::http::uri::PathAndQuery;
use tonic::codegen::http::{HeaderValue, Uri};
use tonic::metadata::MetadataMap;
use tonic::transport::server::Connected;
use tonic::transport::{Channel, Endpoint};
use tonic::{Request, Status, Streaming};
use tonic_prost::ProstCodec;

use crate::connection::{EngineConnectionError, EngineConnectionErrorKind};
use crate::propagation::W3cPropagation;
use crate::session::SecretString;
use crate::socket::SocketError;
use crate::transport::{KEEPALIVE_IDLE, KEEPALIVE_INTERVAL, KEEPALIVE_PROBES};

pub(crate) use protocol::{
    CONNECTED_HEADER, ConnectionData, CredentialReply, GitCredentialRequest,
    RegistryCredentialRequest, connect_path,
};
#[cfg(test)]
pub(crate) use protocol::{ListenRequest, Listening};
pub(crate) use registration::Registration;
use reverse::ReverseServer;
pub(crate) use reverse::{Accepted, Finish, Handler, Lookup, Pending};

/// How much one stream may send before its reader takes some: what a stalled reader costs.
const STREAM_WINDOW: u32 = 256 * 1024;

/// The streams of one session, and what opening another takes.
pub(crate) struct SessionStreams {
    http: reqwest::Client,
    port: u16,
    token: SecretString,
    connect_timeout: Duration,
    propagation: Arc<W3cPropagation>,
    /// Turns true when the session closes. Every stream's connection watches it.
    closed: watch::Sender<bool>,
    /// Opened by the first listener and shared by all, as the Go SDK shares it.
    reverse: Mutex<Option<Arc<ReverseServer>>>,
}

/// One open call to the engine.
pub(crate) struct Call<M> {
    pub(crate) metadata: MetadataMap,
    pub(crate) incoming: Streaming<M>,
    pub(crate) link: Link,
}

impl SessionStreams {
    pub(crate) fn new(
        http: reqwest::Client,
        port: u16,
        token: SecretString,
        connect_timeout: Duration,
        propagation: Arc<W3cPropagation>,
    ) -> Self {
        Self {
            http,
            port,
            token,
            connect_timeout,
            propagation,
            closed: watch::Sender::new(false),
            reverse: Mutex::new(None),
        }
    }

    /// Ends every stream of the session, and every later one as it opens.
    pub(crate) fn close(&self) {
        self.closed.send_replace(true);
    }

    /// Opens a call to `path`, for the object `object_id` when the call is for one.
    ///
    /// The call ends with an abort when its [`Link`] is dropped.
    pub(crate) async fn call<Outgoing, Incoming>(
        &self,
        path: PathAndQuery,
        object_id: Option<&str>,
        outgoing: impl Stream<Item = Outgoing> + Send + 'static,
    ) -> Result<Call<Incoming>, SocketError>
    where
        Outgoing: Message + 'static,
        Incoming: Message + Default + 'static,
    {
        let mut request = Request::new(outgoing);
        *request.metadata_mut() = self.metadata(object_id)?;
        let (channel, link) = self.connect().await?;
        let mut client = tonic::client::Grpc::new(channel);
        client.ready().await.map_err(transport_error)?;
        let codec = ProstCodec::<Outgoing, Incoming>::default();
        let (metadata, incoming, _) = client
            .streaming(request, path, codec)
            .await
            .map_err(SocketError::from_status)?
            .into_parts();
        Ok(Call {
            metadata,
            incoming,
            link,
        })
    }

    /// The reversed connection, opened anew when there is none or the last one ended.
    pub(crate) async fn reverse(&self) -> Result<Arc<ReverseServer>, SocketError> {
        let mut reverse = self.reverse.lock().await;
        if let Some(server) = reverse.as_ref().filter(|server| server.is_alive()) {
            return Ok(Arc::clone(server));
        }
        let server = Arc::new(ReverseServer::open(self).await?);
        *reverse = Some(Arc::clone(&server));
        Ok(server)
    }

    fn metadata(&self, object_id: Option<&str>) -> Result<MetadataMap, SocketError> {
        let mut headers = self.propagation.request_headers().map_err(protocol_error)?;
        let credential = format!("{}:", self.token.expose_for_authentication());
        let mut authorization =
            HeaderValue::from_str(&format!("Basic {}", STANDARD.encode(credential)))
                .map_err(protocol_error)?;
        authorization.set_sensitive(true);
        headers.insert(reqwest::header::AUTHORIZATION, authorization);
        if let Some(id) = object_id {
            let id = HeaderValue::from_str(id).map_err(protocol_error)?;
            headers.insert(protocol::OBJECT_ID_HEADER, id);
        }
        Ok(MetadataMap::from_headers(headers))
    }

    async fn connect(&self) -> Result<(Channel, Link), SocketError> {
        let uri = format!("http://127.0.0.1:{}", self.port)
            .parse::<Uri>()
            .map_err(protocol_error)?;
        let mut connector = HttpConnector::new();
        connector.set_nodelay(true);
        connector.set_keepalive(Some(KEEPALIVE_IDLE));
        connector.set_keepalive_interval(Some(KEEPALIVE_INTERVAL));
        connector.set_keepalive_retries(Some(KEEPALIVE_PROBES));
        let tcp = tokio::time::timeout(self.connect_timeout, connector.call(uri.clone()))
            .await
            .map_err(|_| {
                SocketError::Transport(EngineConnectionError::new(
                    EngineConnectionErrorKind::ConnectTimeout,
                ))
            })?
            .map_err(transport_error)?;
        let (io, link) = Severable::new(tcp.into_inner(), self.closed.subscribe(), ());
        let channel = Endpoint::from(uri)
            .initial_stream_window_size(STREAM_WINDOW)
            .connect_with_connector(Established(Some(TokioIo::new(io))))
            .await
            .map_err(transport_error)?;
        Ok((channel, link))
    }
}

pub(crate) fn protocol_violation() -> SocketError {
    SocketError::Transport(EngineConnectionError::new(
        EngineConnectionErrorKind::Protocol,
    ))
}

fn protocol_error(error: impl std::error::Error + Send + Sync + 'static) -> SocketError {
    SocketError::Transport(EngineConnectionError::with_source(
        EngineConnectionErrorKind::Protocol,
        error,
    ))
}

fn transport_error(error: impl std::error::Error + Send + Sync + 'static) -> SocketError {
    SocketError::Transport(EngineConnectionError::with_source(
        EngineConnectionErrorKind::Transport,
        error,
    ))
}

impl SocketError {
    /// Separates what the engine answered from a failure to hear its answer, which the
    /// library also reports as a status, but with the cause attached.
    pub(crate) fn from_status(status: Status) -> Self {
        if std::error::Error::source(&status).is_some() {
            return transport_error(status);
        }
        Self::Status {
            code: status.code() as i32,
            message: status.message().to_owned(),
        }
    }
}

/// Hands the library the one connection already made. It asks again only to reconnect,
/// which would carry none of the call it lost.
struct Established(Option<TokioIo<Severable<TcpStream>>>);

impl Service<Uri> for Established {
    type Response = TokioIo<Severable<TcpStream>>;
    type Error = io::Error;
    type Future = future::Ready<io::Result<Self::Response>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: Uri) -> Self::Future {
        future::ready(self.0.take().ok_or_else(severed))
    }
}

/// Owns the life of a [`Severable`] connection, which ends when this is dropped.
pub(crate) struct Link {
    _sever: oneshot::Sender<()>,
}

/// A connection that fails every read and write once its [`Link`] is dropped or the session
/// closes, which makes the HTTP library close it, whatever its streams are waiting for.
struct Severable<IO> {
    io: IO,
    /// Resolves when the connection is severed, and is then removed.
    severed: Option<BoxFuture<'static, ()>>,
}

impl<IO> Severable<IO> {
    /// `held` is dropped as soon as the connection ends, for whatever reason.
    fn new(io: IO, mut closed: watch::Receiver<bool>, held: impl Send + 'static) -> (Self, Link) {
        let (sever, dropped) = oneshot::channel::<()>();
        let severed = async move {
            let _held = held;
            let session_closed = async move {
                // An error means that the session itself is gone.
                let _ = closed.wait_for(|closed| *closed).await;
            };
            tokio::select! {
                _ = dropped => {}
                () = session_closed => {}
            }
        };
        let connection = Self {
            io,
            severed: Some(severed.boxed()),
        };
        (connection, Link { _sever: sever })
    }

    fn check(&mut self, context: &mut Context<'_>) -> io::Result<()> {
        if let Some(pending) = self.severed.as_mut()
            && pending.as_mut().poll(context).is_pending()
        {
            return Ok(());
        }
        self.severed = None;
        Err(severed())
    }
}

fn severed() -> io::Error {
    io::ErrorKind::ConnectionAborted.into()
}

impl<IO: AsyncRead + Unpin> AsyncRead for Severable<IO> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        self.check(context)?;
        Pin::new(&mut self.io).poll_read(context, buffer)
    }
}

impl<IO: AsyncWrite + Unpin> AsyncWrite for Severable<IO> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        self.check(context)?;
        Pin::new(&mut self.io).poll_write(context, buffer)
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.check(context)?;
        Pin::new(&mut self.io).poll_flush(context)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.check(context)?;
        Pin::new(&mut self.io).poll_shutdown(context)
    }
}

impl<IO> Connected for Severable<IO> {
    type ConnectInfo = ();

    fn connect_info(&self) {}
}
