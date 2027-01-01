//! The reversed connection, on which the engine calls this process.
//!
//! This process dials the session and asks to turn the connection around, so serving opens
//! no port. All listeners of a session share the connection. The engine names the listener
//! each call is for, and a call for one that nobody serves is refused, in the words of the
//! Go SDK's `reverseServer` (sdk/go/engineconn/reverse.go).

use std::collections::HashMap;
use std::convert::Infallible;
use std::io::{self, Cursor};
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, ready};

use futures::channel::mpsc;
use futures::future::BoxFuture;
use futures::{FutureExt, Stream, StreamExt, stream};
use prost::bytes::Bytes;
use reqwest::StatusCode;
use reqwest::header::{CONNECTION, UPGRADE};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::mpsc::UnboundedSender;
use tokio::sync::oneshot;
use tonic::body::Body;
use tonic::codegen::{Service, http};
use tonic::metadata::{MetadataMap, MetadataValue};
use tonic::server::{Grpc, StreamingService, UnaryService};
use tonic::transport::Server;
use tonic::{Code, Request, Response, Status, Streaming};
use tonic_prost::ProstCodec;

use super::protocol::{
    CONNECT, CONNECTED_HEADER, ConnectionData, CredentialReply, GET_GIT_CREDENTIAL,
    GET_REGISTRY_CREDENTIAL, GitCredentialRequest, OBJECT_ID_HEADER, REVERSE_PATH,
    REVERSE_PROTOCOL, RegistryCredentialRequest, SERVER_ID_HEADER,
};
use super::{Link, STREAM_WINDOW, SessionStreams, Severable, transport_error};
use crate::connection::{EngineConnectionError, EngineConnectionErrorKind};
use crate::socket::SocketError;

/// The largest window HTTP/2 allows. Streams share it, and one that nobody reads keeps the
/// share it filled, so with a small window a few of those would stop all the others.
const CONNECTION_WINDOW: u32 = i32::MAX as u32;

/// The one connection of a session on which the engine calls this process.
pub(crate) struct ReverseServer {
    id: String,
    handlers: Arc<Handlers>,
    _link: Link,
}

impl ReverseServer {
    pub(super) async fn open(streams: &SessionStreams) -> Result<Self, SocketError> {
        let response = streams
            .http
            .get(format!("http://127.0.0.1:{}{REVERSE_PATH}", streams.port))
            .basic_auth(streams.token.expose_for_authentication(), Some(""))
            .header(CONNECTION, "Upgrade")
            .header(UPGRADE, REVERSE_PROTOCOL)
            .send()
            .await
            .map_err(transport_error)?;
        let status = response.status();
        if status != StatusCode::SWITCHING_PROTOCOLS {
            return Err(SocketError::Transport(
                EngineConnectionError::with_http_response(status.as_u16(), None),
            ));
        }
        let header = |name: &str| response.headers().get(name)?.to_str().ok();
        let id = header(SERVER_ID_HEADER)
            .filter(|id| !id.is_empty() && header(UPGRADE.as_str()) == Some(REVERSE_PROTOCOL))
            .ok_or_else(|| {
                SocketError::Transport(EngineConnectionError::new(
                    EngineConnectionErrorKind::Protocol,
                ))
            })?
            .to_owned();
        let mut io = response.upgrade().await.map_err(transport_error)?;
        // The engine starts its side only once this byte says that the response was read.
        io.write_all(&[0]).await.map_err(transport_error)?;
        io.flush().await.map_err(transport_error)?;
        // The engine also starts its side for the first call it makes here, even when it has
        // not read that byte yet. It then takes the byte for HTTP/2, and the connection fails.
        // No call comes before a listener is registered, so wait for HTTP/2 to start first.
        let first = tokio::time::timeout(streams.connect_timeout, io.read_u8())
            .await
            .map_err(|_| {
                SocketError::Transport(EngineConnectionError::new(
                    EngineConnectionErrorKind::ConnectTimeout,
                ))
            })?
            .map_err(transport_error)?;
        let (rest, writer) = tokio::io::split(io);
        let io = tokio::io::join(Cursor::new([first]).chain(rest), writer);

        let handlers = Arc::new(Handlers(Mutex::new(Some(HashMap::new()))));
        let ending = EndHandlers(Arc::clone(&handlers));
        let (io, link) = Severable::new(io, streams.closed.subscribe(), ending);
        let service = ReverseService(Arc::clone(&handlers));
        tokio::spawn(
            Server::builder()
                .initial_stream_window_size(STREAM_WINDOW)
                .initial_connection_window_size(CONNECTION_WINDOW)
                .max_concurrent_streams(u32::MAX)
                .serve_with_incoming(service, stream::iter([Ok::<_, io::Error>(io)])),
        );
        Ok(Self {
            id,
            handlers,
            _link: link,
        })
    }

    /// The name by which a registration refers to this connection.
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    pub(super) fn is_alive(&self) -> bool {
        self.handlers.lock().is_some()
    }

    /// Routes the calls for `listener_id` to `handler` until the returned route is dropped.
    pub(crate) fn route(&self, listener_id: &str, handler: Handler) -> Result<Route, SocketError> {
        let mut handlers = self.handlers.lock();
        let Some(handlers) = handlers.as_mut() else {
            return Err(SocketError::Transport(EngineConnectionError::new(
                EngineConnectionErrorKind::Closed,
            )));
        };
        if handlers.contains_key(listener_id) {
            return Err(SocketError::Status {
                code: Code::AlreadyExists as i32,
                message: "socket already has a listener".to_owned(),
            });
        }
        handlers.insert(listener_id.to_owned(), handler);
        Ok(Route {
            handlers: Arc::clone(&self.handlers),
            listener_id: listener_id.to_owned(),
        })
    }
}

/// What serves one listener. A listener speaks one protocol, and a call in another one is
/// refused.
#[derive(Clone)]
pub(crate) enum Handler {
    Connections(UnboundedSender<Pending>),
    RegistryCredentials(Lookup<RegistryCredentialRequest>),
    GitCredentials(Lookup<GitCredentialRequest>),
}

/// Finds the credential for a request, or none to refuse it.
pub(crate) type Lookup<M> =
    Arc<dyn Fn(M) -> BoxFuture<'static, Option<CredentialReply>> + Send + Sync>;

/// The served listeners, by ID; none once the connection has ended.
struct Handlers(Mutex<Option<HashMap<String, Handler>>>);

impl Handlers {
    fn lock(&self) -> MutexGuard<'_, Option<HashMap<String, Handler>>> {
        // Each critical section is one map operation, so a poisoned map is still whole.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The handler of the one listener that a call names.
    fn of(&self, metadata: &MetadataMap) -> Option<Handler> {
        let mut ids = metadata.get_all(OBJECT_ID_HEADER).iter();
        let (Some(id), None) = (ids.next(), ids.next()) else {
            return None;
        };
        self.lock().as_ref()?.get(id.to_str().ok()?).cloned()
    }
}

/// Drops every handler when the connection ends, which ends their listeners.
struct EndHandlers(Arc<Handlers>);

impl Drop for EndHandlers {
    fn drop(&mut self) {
        self.0.lock().take();
    }
}

/// One served listener.
pub(crate) struct Route {
    handlers: Arc<Handlers>,
    listener_id: String,
}

impl Drop for Route {
    fn drop(&mut self) {
        if let Some(handlers) = self.handlers.lock().as_mut() {
            handlers.remove(&self.listener_id);
        }
    }
}

/// A connection that a client opened and nobody has accepted yet.
///
/// The client already counts as connected, as one waiting in a TCP listener's backlog does.
/// Dropping this refuses it.
pub(crate) struct Pending(Option<Accepted>);

/// This process's ends of an accepted connection.
pub(crate) struct Accepted {
    pub(crate) incoming: Streaming<ConnectionData>,
    pub(crate) outgoing: mpsc::Sender<Bytes>,
    pub(crate) finish: Finish,
}

/// Ends the call when sent or dropped: with the status, or normally.
pub(crate) type Finish = oneshot::Sender<Status>;

impl Pending {
    /// Takes the connection, unless its client has gone.
    pub(crate) fn accept(mut self) -> Option<Accepted> {
        self.0
            .take()
            .filter(|accepted| !accepted.outgoing.is_closed())
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        if let Some(accepted) = self.0.take() {
            let _ = accepted
                .finish
                .send(Status::unavailable("native socket: listener closed"));
        }
    }
}

/// What the engine reads of a connection: its bytes, then that no more follow, then, once
/// the application is done with the connection, the end of the call.
struct Replies {
    /// Removed once the application has ended this direction.
    outgoing: Option<mpsc::Receiver<Bytes>>,
    /// Removed once it has resolved.
    finish: Option<oneshot::Receiver<Status>>,
}

impl Replies {
    /// Waits for the application to finish, and returns the status it refused with, if any.
    fn poll_finish(&mut self, context: &mut Context<'_>) -> Poll<Option<Status>> {
        let Some(finish) = self.finish.as_mut() else {
            return Poll::Ready(None);
        };
        let outcome = ready!(finish.poll_unpin(context));
        self.finish = None;
        Poll::Ready(outcome.ok())
    }
}

impl Stream for Replies {
    type Item = Result<ConnectionData, Status>;

    fn poll_next(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let Some(outgoing) = self.outgoing.as_mut() else {
            return self.poll_finish(context).map(|refused| refused.map(Err));
        };
        if let Some(data) = ready!(outgoing.poll_next_unpin(context)) {
            return Poll::Ready(Some(Ok(ConnectionData {
                data,
                close_write: false,
            })));
        }
        self.outgoing = None;
        // A refused connection never wrote, and ends with its status alone.
        if let Poll::Ready(Some(refused)) = self.poll_finish(context) {
            return Poll::Ready(Some(Err(refused)));
        }
        Poll::Ready(Some(Ok(ConnectionData {
            data: Bytes::new(),
            close_write: true,
        })))
    }
}

/// Serves the engine's calls for the routed listeners.
#[derive(Clone)]
struct ReverseService(Arc<Handlers>);

impl Service<http::Request<Body>> for ReverseService {
    type Response = http::Response<Body>;
    type Error = Infallible;
    type Future = BoxFuture<'static, Result<Self::Response, Infallible>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: http::Request<Body>) -> Self::Future {
        let service = self.clone();
        async move {
            Ok(match request.uri().path() {
                CONNECT => {
                    let codec = ProstCodec::<ConnectionData, ConnectionData>::default();
                    Grpc::new(codec).streaming(service, request).await
                }
                GET_REGISTRY_CREDENTIAL => {
                    let codec = ProstCodec::<CredentialReply, RegistryCredentialRequest>::default();
                    Grpc::new(codec).unary(service, request).await
                }
                GET_GIT_CREDENTIAL => {
                    let codec = ProstCodec::<CredentialReply, GitCredentialRequest>::default();
                    Grpc::new(codec).unary(service, request).await
                }
                _ => Status::unimplemented("unknown service").into_http(),
            })
        }
        .boxed()
    }
}

impl StreamingService<ConnectionData> for ReverseService {
    type Response = ConnectionData;
    type ResponseStream = Replies;
    type Future = std::future::Ready<Result<Response<Replies>, Status>>;

    fn call(&mut self, request: Request<Streaming<ConnectionData>>) -> Self::Future {
        std::future::ready(self.connect(request))
    }
}

impl UnaryService<RegistryCredentialRequest> for ReverseService {
    type Response = CredentialReply;
    type Future = BoxFuture<'static, Result<Response<CredentialReply>, Status>>;

    fn call(&mut self, request: Request<RegistryCredentialRequest>) -> Self::Future {
        match self.0.of(request.metadata()) {
            Some(Handler::RegistryCredentials(lookup)) => answer(&lookup, request),
            _ => unserved("ContainerRegistryAuth"),
        }
    }
}

impl UnaryService<GitCredentialRequest> for ReverseService {
    type Response = CredentialReply;
    type Future = BoxFuture<'static, Result<Response<CredentialReply>, Status>>;

    fn call(&mut self, request: Request<GitCredentialRequest>) -> Self::Future {
        match self.0.of(request.metadata()) {
            Some(Handler::GitCredentials(lookup)) => answer(&lookup, request),
            _ => unserved("GitHTTPAuth"),
        }
    }
}

/// Runs the lookup until it answers, or until the engine gives up, which drops it.
fn answer<M>(
    lookup: &Lookup<M>,
    request: Request<M>,
) -> BoxFuture<'static, Result<Response<CredentialReply>, Status>> {
    let credential = lookup(request.into_inner());
    async move {
        let credential = credential.await;
        // The reason stays here, because it can name what the application keeps secret.
        let refused = || Status::permission_denied("credential lookup failed");
        credential.map(Response::new).ok_or_else(refused)
    }
    .boxed()
}

fn unserved<T: Send + 'static>(service: &str) -> BoxFuture<'static, Result<T, Status>> {
    let status = Status::unimplemented(format!("listener does not serve {service}"));
    std::future::ready(Err(status)).boxed()
}

impl ReverseService {
    fn connect(
        &self,
        request: Request<Streaming<ConnectionData>>,
    ) -> Result<Response<Replies>, Status> {
        let Some(Handler::Connections(handler)) = self.0.of(request.metadata()) else {
            return Err(Status::unavailable("native socket: no server"));
        };

        // Without a buffer, a writer waits for the engine to take what it wrote before.
        let (outgoing, replies) = mpsc::channel(0);
        let (finish, finished) = oneshot::channel();
        // A listener that is closing refuses the connection by dropping it.
        let _ = handler.send(Pending(Some(Accepted {
            incoming: request.into_inner(),
            outgoing,
            finish,
        })));
        let mut response = Response::new(Replies {
            outgoing: Some(replies),
            finish: Some(finished),
        });
        response
            .metadata_mut()
            .insert(CONNECTED_HEADER, MetadataValue::from_static("true"));
        Ok(response)
    }
}
