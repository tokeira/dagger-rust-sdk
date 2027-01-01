//! Connections to Dagger sockets, and from them to this process.
//!
//! A [`Socket`] is something a client can connect to: a port or a Unix socket of a service,
//! a server that talks over its standard input and output, a socket of the host, or this
//! process. Each connection is a live stream of bytes in both directions, which Tokio reads
//! and writes as it does a TCP stream.
//!
//! # Connecting
//!
//! [`dial`] opens a connection to a socket, here to a port of a service:
//!
//! ```no_run
//! # #[cfg(feature = "gen")]
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use dagger_sdk::socket;
//! use tokio::io::{AsyncReadExt, AsyncWriteExt};
//!
//! let client = dagger_sdk::connect().await?;
//! let redis = client
//!     .query()
//!     .container()
//!     .from("redis:8-alpine")
//!     .with_exposed_port(6379)
//!     .as_service();
//! let mut connection = socket::dial(&redis.endpoint_by_port(6379).socket()).await?;
//! connection.write_all(b"PING\r\n").await?;
//! let mut reply = [0; 7];
//! connection.read_exact(&mut reply).await?;
//! assert_eq!(&reply, b"+PONG\r\n");
//! connection.close().await?;
//! client.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Serving
//!
//! [`listen`] makes this process the server of a [`SocketListener`]. A container reaches it
//! through a service endpoint or a mounted Unix socket, and no port of the host is opened:
//!
//! ```no_run
//! # #[cfg(feature = "gen")]
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! use dagger_sdk::socket;
//! use tokio::io::AsyncWriteExt;
//!
//! let client = dagger_sdk::connect().await?;
//! let query = client.query();
//! let listener = query.socket_listener().await?;
//! let server = socket::listen(&listener).await?;
//! tokio::spawn(async move {
//!     while let Ok(mut connection) = server.accept().await {
//!         tokio::spawn(async move {
//!             connection.write_all(b"hello from the host\n").await?;
//!             connection.shutdown().await
//!         });
//!     }
//! });
//!
//! let host = query.service().with_endpoint(
//!     "host",
//!     listener.socket().as_service_endpoint().with_tcp_port(9000),
//! );
//! let greeting = query
//!     .container()
//!     .from("alpine:3.22")
//!     .with_service_binding("host", host)
//!     .with_exec(vec!["nc", "host", "9000"])
//!     .stdout()
//!     .await?;
//! assert_eq!(greeting, "hello from the host\n");
//! client.close().await?;
//! # Ok(())
//! # }
//! ```
//!
//! A module's object becomes a server in the same way, with a `serve` function that the
//! engine calls with a listener of its own.
//!
//! # Forwarding
//!
//! [`forward`] gives a socket a local address, for programs that cannot use this crate:
//!
//! ```no_run
//! # #[cfg(feature = "gen")]
//! # async fn example(service: dagger_sdk::Service) -> Result<(), Box<dyn std::error::Error>> {
//! use dagger_sdk::socket;
//!
//! let local = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
//! socket::forward(local, &service.endpoint_by_port(80).socket()).await?;
//! # Ok(())
//! # }
//! ```
//!
//! # Ending a connection
//!
//! Each direction ends on its own. [`shutdown`](tokio::io::AsyncWriteExt::shutdown) ends
//! what this side writes, and the other side reads the end of the stream; a read returns no
//! bytes once the other side has done the same. What was written before `shutdown` still
//! arrives when the connection is dropped after it.
//!
//! Dropping a connection that [`dial`] returned *before* `shutdown` aborts it: the other
//! side may miss what was written last. A connection from [`Server::accept`] ends normally
//! whenever it is dropped.
//!
//! [`Connection::close`] also reports how the connection ended, which for a server on
//! standard input and output includes a process that failed after its last output.
//!
//! # Limits
//!
//! Sockets use the session that Dagger or this crate started. A client made with a
//! [`ClientConfigBuilder::connection`](crate::ClientConfigBuilder::connection) of its own
//! has only what that connection implements, which is GraphQL, and gets
//! [`SocketError::Unsupported`]. Closing the client ends all its connections and listeners.

// Connections hold a session lease, as generated handles do, so one outlives the client and
// the handles it came from. The behavior follows sdk/go/core/socket of the target release;
// Go's deadlines are left to `tokio::time::timeout`.

use std::error::Error;
use std::fmt;
use std::future::{self, Future};
use std::io;
use std::pin::Pin;
use std::sync::{Arc, OnceLock};
use std::task::{Context, Poll, ready};
use std::time::Duration;

use futures::channel::mpsc;
use futures::{FutureExt, StreamExt, stream};
use prost::bytes::{Buf, Bytes};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::net::TcpListener;
#[cfg(unix)]
use tokio::net::UnixListener;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::sync::{Mutex, oneshot};
use tokio::task::{JoinHandle, JoinSet};
use tonic::Streaming;

use crate::connection::{EngineConnectionError, EngineConnectionErrorKind};
use crate::errors::QueryError;
use crate::lifecycle::SessionHandle;
use crate::stream::{
    Accepted, CONNECTED_HEADER, Call, ConnectionData, Finish, Link, ListenRequest, Listening,
    Pending, connect_path, listen_path,
};
#[cfg(feature = "gen")]
use crate::{Socket, SocketListener};

/// The most bytes in one message, as in the Go SDK. The engine takes larger ones, but small
/// ones keep memory low on each side.
const MAX_WRITE: usize = 64 * 1024;

/// How long a finished connection waits for its final status, as in the Go SDK: a peer that
/// stopped reading must not hold it forever.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// A failure to open, serve, or use a socket connection.
///
/// A read of a [`Connection`] reports it inside an [`io::Error`], whose
/// [`get_ref`](io::Error::get_ref) returns it. A write to a connection that has ended fails
/// with [`io::ErrorKind::BrokenPipe`] alone; reading or [`Connection::close`] gives the
/// reason.
#[non_exhaustive]
#[derive(Clone)]
pub enum SocketError {
    /// The engine did not resolve the socket or the listener.
    Unresolved(QueryError),
    /// The client's engine connection came from the caller, and carries only GraphQL.
    Unsupported,
    /// The client was closed.
    ClientClosed,
    /// The engine's session could not be reached, or stopped answering.
    Transport(EngineConnectionError),
    /// The engine refused or aborted the connection: nothing serves the socket, for example,
    /// or the process behind it failed.
    Status {
        /// The gRPC status code.
        code: i32,
        /// The engine's message.
        message: String,
    },
    /// The listener no longer accepts connections.
    ListenerClosed,
    /// The local listener given to [`forward`] failed.
    Accept(Arc<io::Error>),
    /// The engine did not confirm the end of a connection within five seconds.
    CloseTimeout,
}

impl fmt::Display for SocketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unresolved(_) => "the socket could not be resolved",
            Self::Unsupported => "the client's engine connection does not support sockets",
            Self::ClientClosed => "the client is closed",
            Self::Transport(_) => "the connection to the engine's session failed",
            Self::Status { code, message } => {
                return write!(
                    formatter,
                    "socket connection aborted: {message} (gRPC code {code})"
                );
            }
            Self::ListenerClosed => "the socket listener is closed",
            Self::Accept(_) => "the local listener could not accept a connection",
            Self::CloseTimeout => "the engine did not confirm the end of the connection in time",
        })
    }
}

impl fmt::Debug for SocketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unresolved(error) => formatter.debug_tuple("Unresolved").field(error).finish(),
            Self::Unsupported => formatter.write_str("Unsupported"),
            Self::ClientClosed => formatter.write_str("ClientClosed"),
            Self::Transport(error) => formatter.debug_tuple("Transport").field(error).finish(),
            Self::Status { code, message } => formatter
                .debug_struct("Status")
                .field("code", code)
                .field("message", message)
                .finish(),
            Self::ListenerClosed => formatter.write_str("ListenerClosed"),
            Self::Accept(error) => formatter.debug_tuple("Accept").field(error).finish(),
            Self::CloseTimeout => formatter.write_str("CloseTimeout"),
        }
    }
}

impl Error for SocketError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Unresolved(error) => Some(error),
            Self::Transport(error) => Some(error),
            Self::Accept(error) => Some(error.as_ref()),
            Self::Unsupported
            | Self::ClientClosed
            | Self::Status { .. }
            | Self::ListenerClosed
            | Self::CloseTimeout => None,
        }
    }
}

impl From<QueryError> for SocketError {
    fn from(error: QueryError) -> Self {
        Self::Unresolved(error)
    }
}

fn aborted(error: SocketError) -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, error)
}

fn protocol_violation() -> SocketError {
    SocketError::Transport(EngineConnectionError::new(
        EngineConnectionErrorKind::Protocol,
    ))
}

/// Opens a new connection to `socket`.
///
/// The engine starts what the socket belongs to when it has to, such as a service. Dropping
/// the returned future gives up; [`tokio::time::timeout`] bounds the wait.
///
/// # Errors
///
/// Fails when the engine refuses the connection, for example with [`SocketError::Status`]
/// when nothing serves the socket.
#[cfg(feature = "gen")]
pub async fn dial(socket: &Socket) -> Result<Connection, SocketError> {
    let id = socket.id().await?;
    dial_id(&socket.session, id.as_str()).await
}

pub(crate) async fn dial_id(session: &SessionHandle, id: &str) -> Result<Connection, SocketError> {
    let (outgoing, messages) = mpsc::channel(0);
    let messages = messages.map(|data| ConnectionData {
        data,
        close_write: false,
    });
    let opened = async {
        let Call {
            metadata,
            mut incoming,
            link,
        } = session
            .streams()?
            .call(connect_path(), Some(id), messages)
            .await?;
        if metadata.get(CONNECTED_HEADER).is_none() {
            // A refusal that arrives after the response began is in the final status.
            return match incoming.message().await {
                Err(status) => Err(SocketError::from_status(status)),
                Ok(_) => Err(protocol_violation()),
            };
        }
        Ok((incoming, link))
    };
    let (incoming, link) = opened.await.map_err(|error| session.stream_error(error))?;
    Ok(Connection {
        incoming: Some(incoming),
        buffered: Bytes::new(),
        end: None,
        outgoing: Some(outgoing),
        side: Side::Dialled(Some(link)),
        session: session.clone(),
    })
}

/// A live stream of bytes to or from a socket.
///
/// It implements Tokio's [`AsyncRead`] and [`AsyncWrite`]. The [module](self) describes how
/// a connection ends. It keeps the client's session open, as every generated handle does.
pub struct Connection {
    /// Removed once the call has ended and its status is known.
    incoming: Option<Streaming<ConnectionData>>,
    buffered: Bytes,
    /// What every read returns once the buffered bytes are gone.
    end: Option<Result<(), SocketError>>,
    /// Removed by `shutdown`.
    outgoing: Option<mpsc::Sender<Bytes>>,
    side: Side,
    session: SessionHandle,
}

/// What keeps a connection open, which depends on the side that opened it.
enum Side {
    Dialled(Option<Link>),
    Accepted(Option<Finish>),
}

impl Connection {
    fn accepted(accepted: Accepted, session: SessionHandle) -> Self {
        Self {
            incoming: Some(accepted.incoming),
            buffered: Bytes::new(),
            end: None,
            outgoing: Some(accepted.outgoing),
            side: Side::Accepted(Some(accepted.finish)),
            session,
        }
    }

    /// Ends the connection and reports how it ended.
    ///
    /// This side writes no more, and bytes not yet read are discarded. For a connection that
    /// [`dial`] returned, this waits up to five seconds for the engine to take the last
    /// bytes written and give the final status.
    ///
    /// # Errors
    ///
    /// Returns the failure that aborted the connection, or [`SocketError::CloseTimeout`]
    /// when the other side kept it open.
    pub async fn close(mut self) -> Result<(), SocketError> {
        self.outgoing = None;
        if let Some(Err(error)) = &self.end {
            return Err(error.clone());
        }
        let Side::Dialled(_) = self.side else {
            return Ok(());
        };
        let Some(mut incoming) = self.incoming.take() else {
            return Ok(());
        };
        match tokio::time::timeout(CLOSE_TIMEOUT, final_status(&mut incoming)).await {
            Ok(outcome) => outcome.map_err(|error| self.session.stream_error(error)),
            Err(_) => Err(SocketError::CloseTimeout),
        }
    }

    /// Records the end of the call, after which the engine needs nothing more of this side.
    fn settle(&mut self, outcome: Result<(), SocketError>) {
        self.incoming = None;
        if self.end.is_none() {
            self.end = Some(outcome);
        }
    }

    /// Lets the engine finish an accepted connection whose two directions have both ended.
    fn finish_accepted(&mut self) {
        if let Side::Accepted(finish) = &mut self.side
            && self.outgoing.is_none()
            && matches!(self.end, Some(Ok(())))
        {
            *finish = None;
        }
    }
}

/// Reads a call to its end, discarding what still arrives.
async fn final_status(incoming: &mut Streaming<ConnectionData>) -> Result<(), SocketError> {
    while incoming
        .message()
        .await
        .map_err(SocketError::from_status)?
        .is_some()
    {}
    Ok(())
}

impl fmt::Debug for Connection {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Connection")
            .field("dialled", &matches!(self.side, Side::Dialled(_)))
            .field("read_ended", &self.end.is_some())
            .field("write_ended", &self.outgoing.is_none())
            .finish()
    }
}

impl AsyncRead for Connection {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buffer.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        loop {
            if self.buffered.has_remaining() {
                let length = self.buffered.len().min(buffer.remaining());
                buffer.put_slice(&self.buffered.split_to(length));
                return Poll::Ready(Ok(()));
            }
            if let Some(end) = &self.end {
                return Poll::Ready(end.clone().map_err(aborted));
            }
            let next = match self.incoming.as_mut() {
                Some(incoming) => ready!(incoming.poll_next_unpin(context)),
                None => None,
            };
            match next {
                Some(Ok(message)) => {
                    self.buffered = message.data;
                    if message.close_write {
                        // The call stays open, for what this side still writes.
                        self.end = Some(Ok(()));
                    }
                }
                Some(Err(status)) => {
                    let error = self.session.stream_error(SocketError::from_status(status));
                    self.settle(Err(error));
                }
                None => self.settle(Ok(())),
            }
            self.finish_accepted();
        }
    }
}

impl AsyncWrite for Connection {
    fn poll_write(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &[u8],
    ) -> Poll<io::Result<usize>> {
        let Some(outgoing) = self.outgoing.as_mut() else {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        };
        // The call no longer takes messages once it has ended; reading gives its status.
        ready!(outgoing.poll_ready(context)).map_err(|_| io::ErrorKind::BrokenPipe)?;
        let length = buffer.len().min(MAX_WRITE);
        if length > 0 {
            outgoing
                .start_send(Bytes::copy_from_slice(&buffer[..length]))
                .map_err(|_| io::ErrorKind::BrokenPipe)?;
        }
        Poll::Ready(Ok(length))
    }

    fn poll_flush(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<io::Result<()>> {
        // The channel is ready again once the call has taken the last message.
        if let Some(outgoing) = self.outgoing.as_mut() {
            ready!(outgoing.poll_ready(context)).map_err(|_| io::ErrorKind::BrokenPipe)?;
        }
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        // The call still sends a message the channel holds before it ends this direction.
        self.outgoing = None;
        self.finish_accepted();
        Poll::Ready(Ok(()))
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        let Side::Dialled(link) = &mut self.side else {
            return;
        };
        // After `shutdown`, the last bytes may still be on their way, and severing the link
        // would lose them. TCP sends them after a drop too.
        if self.outgoing.is_none()
            && let Some(mut incoming) = self.incoming.take()
            && let Some(link) = link.take()
            && let Ok(runtime) = tokio::runtime::Handle::try_current()
        {
            let session = self.session.clone();
            runtime.spawn(async move {
                let _ = tokio::time::timeout(CLOSE_TIMEOUT, final_status(&mut incoming)).await;
                drop((link, session));
            });
        }
    }
}

/// Serves `listener`: each connection to its socket is returned by [`Server::accept`].
///
/// A listener has one server at a time. Once it is closed, another can serve the same
/// listener, also from another call of the module that created it.
///
/// # Errors
///
/// Fails when the engine refuses the registration, for example with [`SocketError::Status`]
/// when something already serves the listener.
#[cfg(feature = "gen")]
pub async fn listen(listener: &SocketListener) -> Result<Server, SocketError> {
    let id = listener.id().await?;
    listen_id(&listener.session, id.as_str()).await
}

pub(crate) async fn listen_id(session: &SessionHandle, id: &str) -> Result<Server, SocketError> {
    register(session, id)
        .await
        .map_err(|error| session.stream_error(error))
}

async fn register(session: &SessionHandle, id: &str) -> Result<Server, SocketError> {
    let streams = session.streams()?;
    let reverse = streams.reverse().await?;
    let (pending, incoming) = tokio::sync::mpsc::unbounded_channel();
    let route = reverse.route(id, pending)?;
    let (release, released) = oneshot::channel::<()>();
    let request = ListenRequest {
        listener_id: id.to_owned(),
        server_id: reverse.id().to_owned(),
    };
    // The engine keeps the registration for as long as this stream is open.
    let requests = stream::once(future::ready(request))
        .chain(stream::once(released).filter_map(|_| future::ready(None)));
    let Call {
        incoming: mut answers,
        link,
        ..
    } = streams
        .call::<_, Listening>(listen_path(), None, requests)
        .await?;
    match answers.message().await {
        Ok(Some(_)) => {}
        Ok(None) => return Err(protocol_violation()),
        Err(status) => return Err(SocketError::from_status(status)),
    }

    let failure = Arc::new(OnceLock::new());
    let registration = tokio::spawn({
        let failure = Arc::clone(&failure);
        async move {
            let _link = link;
            let outcome = match answers.message().await {
                Ok(_) => Ok(()),
                Err(status) => Err(SocketError::from_status(status)),
            };
            if let Err(error) = &outcome {
                let _ = failure.set(error.clone());
            }
            // Ends `accept`, which then finds the failure already recorded.
            drop(route);
            outcome
        }
    });
    Ok(Server {
        incoming: Mutex::new(incoming),
        release,
        registration,
        failure,
        session: session.clone(),
    })
}

/// Accepts the connections to a [`SocketListener`]'s socket.
///
/// Dropping it stops serving. Connections already accepted continue, and those still
/// waiting are refused.
pub struct Server {
    incoming: Mutex<UnboundedReceiver<Pending>>,
    release: oneshot::Sender<()>,
    registration: JoinHandle<Result<(), SocketError>>,
    failure: Arc<OnceLock<SocketError>>,
    session: SessionHandle,
}

impl Server {
    /// Waits for the next connection.
    ///
    /// Several tasks can wait at once. Dropping the returned future loses no connection.
    ///
    /// # Errors
    ///
    /// Fails once the listener has ended, and then always: with [`SocketError::ClientClosed`]
    /// when the client was closed, with the engine's failure when it gave one, and otherwise
    /// with [`SocketError::ListenerClosed`].
    pub async fn accept(&self) -> Result<Connection, SocketError> {
        let mut incoming = self.incoming.lock().await;
        while let Some(pending) = incoming.recv().await {
            if let Some(accepted) = pending.accept() {
                return Ok(Connection::accepted(accepted, self.session.clone()));
            }
        }
        let error = self.failure.get().cloned();
        Err(self
            .session
            .stream_error(error.unwrap_or(SocketError::ListenerClosed)))
    }

    /// Stops serving, and waits until the engine has released the listener.
    ///
    /// After this, the listener can be served again. Connections already accepted continue.
    ///
    /// # Errors
    ///
    /// Fails when the engine did not confirm the release.
    pub async fn close(self) -> Result<(), SocketError> {
        // Refuse the connections that wait, and those still arriving, before the release.
        drop(self.incoming);
        drop(self.release);
        match self.registration.await {
            Ok(outcome) => outcome.map_err(|error| self.session.stream_error(error)),
            // The runtime is shutting down.
            Err(_) => Err(SocketError::ListenerClosed),
        }
    }
}

impl fmt::Debug for Server {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Server")
            .field("serving", &!self.registration.is_finished())
            .finish_non_exhaustive()
    }
}

/// Connects every connection that `listener` accepts to `socket`.
///
/// This runs until the local listener fails or the client is closed. Dropping the returned
/// future stops it: it closes the local listener and every connection made through it. A
/// connection that fails ends alone.
///
/// # Errors
///
/// Fails when the engine does not know `socket`, when `listener` cannot accept, and when the
/// client is closed.
#[cfg(feature = "gen")]
pub async fn forward<L: LocalListener>(listener: L, socket: &Socket) -> Result<(), SocketError> {
    let id = socket.id().await?;
    forward_id(listener, &socket.session, id.as_str()).await
}

pub(crate) async fn forward_id<L: LocalListener>(
    listener: L,
    session: &SessionHandle,
    id: &str,
) -> Result<(), SocketError> {
    // Fail before accepting anything when no connection could ever be made.
    session.streams()?;
    let id: Arc<str> = Arc::from(id);
    // Dropping the set ends the tasks, and with them their connections.
    let mut active = JoinSet::new();
    loop {
        tokio::select! {
            accepted = listener.accept_local() => {
                let mut local = match accepted {
                    Ok(local) => local,
                    // The client gave up while it waited, which is no fault of the listener.
                    Err(error) if error.kind() == io::ErrorKind::ConnectionAborted => continue,
                    Err(error) => return Err(SocketError::Accept(Arc::new(error))),
                };
                let (session, id) = (session.clone(), Arc::clone(&id));
                active.spawn(async move {
                    let mut remote = dial_id(&session, &id).await?;
                    // Either side's failure ends both, and is the client's to notice.
                    let _ = tokio::io::copy_bidirectional_with_sizes(
                        &mut local,
                        &mut remote,
                        MAX_WRITE,
                        MAX_WRITE,
                    )
                    .await;
                    Ok(())
                });
            }
            Some(finished) = active.join_next() => {
                if let Ok(Err(SocketError::ClientClosed)) = finished {
                    return Err(SocketError::ClientClosed);
                }
            }
        }
    }
}

/// A local listener that [`forward`] accepts connections from.
///
/// It is implemented for Tokio's `TcpListener` and, on Unix, its `UnixListener`, and cannot
/// be implemented elsewhere.
pub trait LocalListener: private::Accept {}

impl LocalListener for TcpListener {}

#[cfg(unix)]
impl LocalListener for UnixListener {}

mod private {
    use super::{AsyncRead, AsyncWrite, Future, io};

    /// What `forward` needs of a listener, out of reach of other crates.
    pub trait Accept {
        type Stream: AsyncRead + AsyncWrite + Send + Unpin + 'static;

        fn accept_local(&self) -> impl Future<Output = io::Result<Self::Stream>> + Send;
    }
}

impl private::Accept for TcpListener {
    type Stream = tokio::net::TcpStream;

    fn accept_local(&self) -> impl Future<Output = io::Result<Self::Stream>> + Send {
        self.accept()
            .map(|accepted| accepted.map(|(local, _)| local))
    }
}

#[cfg(unix)]
impl private::Accept for UnixListener {
    type Stream = tokio::net::UnixStream;

    fn accept_local(&self) -> impl Future<Output = io::Result<Self::Stream>> + Send {
        self.accept()
            .map(|accepted| accepted.map(|(local, _)| local))
    }
}
