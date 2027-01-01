//! Socket connections against a session that speaks the engine's stream protocol.
//!
//! The fixture serves gRPC and the reversed connection on one loopback port, as the engine
//! and the CLI do. The cases follow `socket_test.go` and `listen_test.go` in
//! sdk/go/core/socket, and add what only this implementation can get wrong: severed
//! connections, session leases, and the windows that streams share.

use std::collections::{HashMap, HashSet};
use std::convert::Infallible;
use std::io;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use futures::future::BoxFuture;
use futures::stream::BoxStream;
use futures::{FutureExt, StreamExt, stream};
use hyper_util::rt::TokioIo;
use prost::bytes::Bytes;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};
use tonic::body::Body;
use tonic::codegen::{Service, http};
use tonic::server::StreamingService;
use tonic::transport::{Channel, Endpoint, Server as GrpcServer};
use tonic::{Code, Request, Response, Status, Streaming};
use tonic_prost::ProstCodec;

use crate::connection::{EngineConnection, EngineConnectionError};
use crate::graphql::{RawRequest, RawResponse, ResponseData};
use crate::lifecycle::SessionHandle;
use crate::preflight::PropagationEnvironment;
use crate::session::SecretString;
use crate::socket::{Connection, SocketError, dial_id, forward_id, listen_id};
use crate::stream::{ConnectionData, ListenRequest, Listening, connect_path};
use crate::transport::{LoopbackTransportFactory, ReqwestLoopbackFactory};

/// `Basic` and the base64 form of `test-token:`.
const AUTHORIZATION: &str = "Basic dGVzdC10b2tlbjo=";
/// Bounds a wait that only a defect makes long.
const PATIENCE: Duration = Duration::from_secs(20);

type Replies = BoxStream<'static, Result<ConnectionData, Status>>;
type Handler = dyn Fn(String, Streaming<ConnectionData>) -> BoxFuture<'static, Result<Replies, Status>>
    + Send
    + Sync;

fn data(bytes: impl Into<Bytes>) -> ConnectionData {
    ConnectionData {
        data: bytes.into(),
        close_write: false,
    }
}

fn close_write() -> ConnectionData {
    ConnectionData {
        data: Bytes::new(),
        close_write: true,
    }
}

/// The engine's next message of a connection that is still in order.
async fn next(replies: &mut Streaming<ConnectionData>) -> Option<ConnectionData> {
    within(replies.message()).await.expect("no abort")
}

pub(crate) async fn within<T>(future: impl Future<Output = T>) -> T {
    tokio::time::timeout(PATIENCE, future)
        .await
        .expect("the operation should have finished")
}

/// A session that answers `Socket.Connect` with `handler` and routes listeners.
#[derive(Clone)]
pub(crate) struct Engine {
    handler: Arc<Handler>,
    port: u16,
    /// The reversed connections, by the server ID the fixture gave each.
    reversed: Arc<Mutex<HashMap<String, Channel>>>,
    /// The channel that serves each registered listener.
    pub(crate) listeners: Arc<Mutex<HashMap<String, Channel>>>,
    /// Severs the reversed connections opened so far.
    cut: Arc<Mutex<Vec<oneshot::Sender<()>>>>,
    /// How long the fixture leaves the byte unread that ends the upgrade.
    unread: Arc<Mutex<Duration>>,
    /// The reversed connections on which the fixture has started HTTP/2.
    started: Arc<Mutex<HashSet<String>>>,
}

impl Engine {
    async fn start<F>(
        handler: impl Fn(String, Streaming<ConnectionData>) -> F + Send + Sync + 'static,
    ) -> Self
    where
        F: Future<Output = Result<Replies, Status>> + Send + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("fixture port");
        let engine = Self {
            handler: Arc::new(move |id, incoming| handler(id, incoming).boxed()),
            port: listener.local_addr().expect("fixture address").port(),
            reversed: Arc::default(),
            listeners: Arc::default(),
            cut: Arc::default(),
            unread: Arc::default(),
            started: Arc::default(),
        };
        let serving = engine.clone();
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                tokio::spawn(serving.clone().serve(tcp));
            }
        });
        engine
    }

    pub(crate) async fn idle() -> Self {
        Self::start(|_, _| async { Err(Status::unavailable("nothing to connect to")) }).await
    }

    async fn serve(self, tcp: TcpStream) {
        let mut first = [0; 3];
        while tcp
            .peek(&mut first)
            .await
            .is_ok_and(|length| (1..3).contains(&length))
        {
            tokio::task::yield_now().await;
        }
        if &first == b"GET" {
            self.reverse(tcp).await;
            return;
        }
        let _ = GrpcServer::builder()
            .serve_with_incoming(self, stream::iter([Ok::<_, io::Error>(tcp)]))
            .await;
    }

    async fn reverse(self, mut tcp: TcpStream) {
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            head.push(tcp.read_u8().await.expect("a whole request head"));
        }
        let head = String::from_utf8(head)
            .expect("an ASCII head")
            .to_ascii_lowercase();
        assert!(head.starts_with("get /socketserver http/1.1\r\n"), "{head}");
        assert!(head.contains("upgrade: dagger-socket-v1\r\n"), "{head}");
        let authorization = format!("authorization: {}\r\n", AUTHORIZATION.to_ascii_lowercase());
        assert!(
            head.contains(&authorization),
            "the session token is missing"
        );

        let id = format!("server-{}", self.reversed.lock().expect("lock").len());
        let response = format!(
            "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\n\
             Upgrade: dagger-socket-v1\r\nDagger-Socket-Server: {id}\r\n\r\n"
        );
        tcp.write_all(response.as_bytes())
            .await
            .expect("fixture write");
        let unread = *self.unread.lock().expect("lock");
        tokio::time::sleep(unread).await;
        assert_eq!(tcp.read_u8().await.expect("the ready byte"), 0);
        self.started.lock().expect("lock").insert(id.clone());

        // A relay lets a test cut the connection as a lost session would.
        let (near, mut far) = tokio::io::duplex(64 * 1024);
        let (cut, severed) = oneshot::channel::<()>();
        self.cut.lock().expect("lock").push(cut);
        tokio::spawn(async move {
            tokio::select! {
                _ = tokio::io::copy_bidirectional(&mut tcp, &mut far) => {}
                _ = severed => {}
            }
        });
        let mut io = Some(TokioIo::new(near));
        let channel = Endpoint::from_static("http://sdk")
            .connect_with_connector(Once(move || {
                io.take().ok_or(io::ErrorKind::NotConnected.into())
            }))
            .await
            .expect("the SDK serves HTTP/2");
        self.reversed.lock().expect("lock").insert(id, channel);
    }

    fn reversed_channel(&self, server_id: &str) -> Option<Channel> {
        self.reversed.lock().expect("lock").get(server_id).cloned()
    }

    /// Ends every reversed connection.
    fn cut_reversed(&self) {
        self.cut.lock().expect("lock").clear();
    }

    /// Opens a connection to `listener` as the engine does for a client.
    pub(crate) async fn connect(
        &self,
        listener: &str,
    ) -> Result<(mpsc::Sender<ConnectionData>, Streaming<ConnectionData>), Status> {
        let channel = self.listeners.lock().expect("lock").get(listener).cloned();
        let channel = channel.ok_or_else(|| Status::unavailable("native socket: no server"))?;
        connect_on(channel, listener).await
    }

    pub(crate) fn session(&self) -> SessionHandle {
        let token = SecretString::new("test-token").expect("non-empty");
        let connection = ReqwestLoopbackFactory
            .loopback(
                self.port,
                token,
                PATIENCE,
                PropagationEnvironment::for_test(None, None, None),
                None,
            )
            .expect("fixed loopback client construction succeeds");
        let streams = connection.streams();
        SessionHandle::with_streams(Box::new(connection), streams, None, None)
    }
}

async fn connect_on(
    channel: Channel,
    listener: &str,
) -> Result<(mpsc::Sender<ConnectionData>, Streaming<ConnectionData>), Status> {
    let (sender, messages) = mpsc::channel(1);
    let messages = stream::unfold(messages, |mut messages| async {
        messages.recv().await.map(|message| (message, messages))
    });
    let mut request = Request::new(messages);
    let id = listener.parse().expect("an ASCII ID");
    request.metadata_mut().insert("dagger-object-id", id);
    let mut client = tonic::client::Grpc::new(channel);
    client
        .ready()
        .await
        .map_err(|error| Status::unavailable(error.to_string()))?;
    let codec = ProstCodec::<ConnectionData, ConnectionData>::default();
    let response = client.streaming(request, connect_path(), codec).await?;
    assert_eq!(
        response
            .metadata()
            .get("dagger-socket-connected")
            .expect("confirmed"),
        "true"
    );
    Ok((sender, response.into_inner()))
}

/// A connector that hands over what its closure returns.
struct Once<F>(F);

impl<F, IO> Service<http::Uri> for Once<F>
where
    F: FnMut() -> io::Result<IO>,
{
    type Response = IO;
    type Error = io::Error;
    type Future = std::future::Ready<io::Result<IO>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, _: http::Uri) -> Self::Future {
        std::future::ready(self.0())
    }
}

impl Service<http::Request<Body>> for Engine {
    type Response = http::Response<Body>;
    type Error = Infallible;
    type Future = BoxFuture<'static, Result<Self::Response, Infallible>>;

    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), Infallible>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: http::Request<Body>) -> Self::Future {
        let engine = self.clone();
        async move {
            if request
                .headers()
                .get("authorization")
                .is_none_or(|value| value != AUTHORIZATION)
            {
                return Ok(Status::unauthenticated("wrong token").into_http());
            }
            Ok(
                if request.uri().path() == "/dagger.stream.v1.Socket/Connect" {
                    let codec = ProstCodec::<ConnectionData, ConnectionData>::default();
                    tonic::server::Grpc::new(codec)
                        .streaming(engine, request)
                        .await
                } else {
                    assert_eq!(
                        request.uri().path(),
                        "/dagger.stream.v1.SocketListener/Listen"
                    );
                    let codec = ProstCodec::<Listening, ListenRequest>::default();
                    tonic::server::Grpc::new(codec)
                        .streaming(engine, request)
                        .await
                },
            )
        }
        .boxed()
    }
}

impl StreamingService<ConnectionData> for Engine {
    type Response = ConnectionData;
    type ResponseStream = Replies;
    type Future = BoxFuture<'static, Result<Response<Replies>, Status>>;

    fn call(&mut self, request: Request<Streaming<ConnectionData>>) -> Self::Future {
        let id = request
            .metadata()
            .get("dagger-object-id")
            .expect("an object ID");
        let id = id.to_str().expect("an ASCII ID").to_owned();
        let replies = (self.handler)(id, request.into_inner());
        async move {
            let mut response = Response::new(replies.await?);
            let confirmed = "true".parse().expect("an ASCII value");
            response
                .metadata_mut()
                .insert("dagger-socket-connected", confirmed);
            Ok(response)
        }
        .boxed()
    }
}

impl StreamingService<ListenRequest> for Engine {
    type Response = Listening;
    type ResponseStream = BoxStream<'static, Result<Listening, Status>>;
    type Future = BoxFuture<'static, Result<Response<Self::ResponseStream>, Status>>;

    fn call(&mut self, request: Request<Streaming<ListenRequest>>) -> Self::Future {
        let engine = self.clone();
        async move {
            let mut requests = request.into_inner();
            let registration = requests.message().await?.expect("one registration");
            let id = registration.listener_id;
            if id == "refused" {
                return Err(Status::failed_precondition("no such listener"));
            }
            // The engine would call at once, which takes the ready byte for HTTP/2.
            if !engine
                .started
                .lock()
                .expect("lock")
                .contains(&registration.server_id)
            {
                return Err(Status::internal("registered before HTTP/2 started"));
            }
            // The SDK can register before the fixture has finished its handshake.
            let channel = loop {
                if let Some(channel) = engine.reversed_channel(&registration.server_id) {
                    break channel;
                }
                tokio::task::yield_now().await;
            };
            engine
                .listeners
                .lock()
                .expect("lock")
                .insert(id.clone(), channel);
            let listening = stream::iter([Ok(Listening {})]);
            // The registration lasts until the SDK ends its stream.
            let released = stream::once(async move {
                let end = requests.message().await;
                engine.listeners.lock().expect("lock").remove(&id);
                end
            })
            .filter_map(|end| std::future::ready(end.err().map(Err)));
            Ok(Response::new(listening.chain(released).boxed()))
        }
        .boxed()
    }
}

fn socket_error(error: &io::Error) -> &SocketError {
    error
        .get_ref()
        .and_then(|source| source.downcast_ref())
        .expect("a socket error")
}

pub(crate) fn assert_status(error: &SocketError, expected: Code, text: &str) {
    let SocketError::Status { code, message } = error else {
        panic!("expected a status, got {error:?}");
    };
    assert_eq!((*code, message.as_str()), (expected as i32, text));
}

/// Counts what a client writes and answers with the total, once `resume` allows reading.
fn count(
    resume: Option<oneshot::Receiver<()>>,
    mut incoming: Streaming<ConnectionData>,
) -> Replies {
    stream::once(async move {
        if let Some(resume) = resume {
            let _ = resume.await;
        }
        let mut total = 0;
        while let Some(message) = incoming.message().await? {
            total += message.data.len();
        }
        Ok(data(total.to_string()))
    })
    .boxed()
}

/// Writes until the connection takes no more, and returns how much it took.
async fn fill(connection: &mut Connection, payload: &[u8]) -> usize {
    let mut written = 0;
    while written < payload.len() {
        let write = connection.write(&payload[written..]);
        match tokio::time::timeout(Duration::from_millis(500), write).await {
            Ok(length) => written += length.expect("an open connection"),
            Err(_) => break,
        }
    }
    written
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stalled_peer_blocks_its_writer_and_no_other_connection() {
    let (resume, stalled) = oneshot::channel();
    let stalled = Mutex::new(Some(stalled));
    let engine = Engine::start(move |id, incoming| {
        let resume = (id == "slow")
            .then(|| stalled.lock().expect("lock").take())
            .flatten();
        async move { Ok(count(resume, incoming)) }
    })
    .await;
    let session = engine.session();

    let payload = vec![b'a'; 8 << 20];
    let mut slow = within(dial_id(&session, "slow")).await.expect("connected");
    let written = fill(&mut slow, &payload).await;
    assert!(
        written > 0 && written < payload.len(),
        "{written} bytes were taken"
    );

    let mut fast = within(dial_id(&session, "fast")).await.expect("connected");
    within(fast.write_all(b"abc")).await.expect("written");
    within(fast.shutdown()).await.expect("ended");
    let mut reply = String::new();
    within(fast.read_to_string(&mut reply)).await.expect("read");
    assert_eq!(reply, "3");

    // A write that gave up took nothing, so the rest continues where the count stopped.
    resume.send(()).expect("the peer still waits");
    within(slow.write_all(&payload[written..]))
        .await
        .expect("written");
    within(slow.shutdown()).await.expect("ended");
    let mut reply = String::new();
    within(slow.read_to_string(&mut reply)).await.expect("read");
    assert_eq!(reply, payload.len().to_string());
}

/// Answers with the end of the stream, then reports what the client still writes.
async fn half_closing_engine() -> (Engine, mpsc::UnboundedReceiver<Vec<u8>>) {
    let (report, received) = mpsc::unbounded_channel();
    let engine = Engine::start(move |_, mut incoming| {
        let report = report.clone();
        async move {
            let rest = stream::once(async move {
                let mut all = Vec::new();
                while let Some(message) = incoming.message().await? {
                    all.extend_from_slice(&message.data);
                }
                let _ = report.send(all);
                Ok::<_, Status>(())
            })
            .filter_map(|end| std::future::ready(end.err().map(Err)));
            Ok(stream::iter([Ok(close_write())]).chain(rest).boxed())
        }
    })
    .await;
    (engine, received)
}

#[tokio::test(flavor = "multi_thread")]
async fn a_client_still_writes_after_the_peer_ends_its_direction() {
    let (engine, mut received) = half_closing_engine().await;
    let session = engine.session();
    let mut connection = within(dial_id(&session, "half-close"))
        .await
        .expect("connected");
    assert_eq!(within(connection.read(&mut [0; 8])).await.expect("read"), 0);
    within(connection.write_all(b"reply"))
        .await
        .expect("written");
    within(connection.close()).await.expect("a normal end");
    assert_eq!(
        received
            .try_recv()
            .expect("delivered before close returned"),
        b"reply"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn what_was_written_before_shutdown_arrives_after_a_drop() {
    let (engine, mut received) = half_closing_engine().await;
    let session = engine.session();
    let mut connection = within(dial_id(&session, "drop")).await.expect("connected");
    let payload = vec![b'x'; 300_000];
    within(connection.write_all(&payload))
        .await
        .expect("written");
    within(connection.shutdown()).await.expect("ended");
    // The connection was the last lease, so the session waits for it too.
    drop(session);
    drop(connection);
    assert_eq!(within(received.recv()).await.expect("delivered"), payload);
}

/// Reports when it is dropped, which the fixture's server does with a cancelled response.
struct Cancelled(Option<oneshot::Sender<()>>);

impl Drop for Cancelled {
    fn drop(&mut self) {
        let _ = self.0.take().map(|cancelled| cancelled.send(()));
    }
}

/// Accepts one connection, never reads it, and reports when it is cancelled.
async fn stuck_engine() -> (Engine, oneshot::Receiver<()>) {
    let (cancelled, seen) = oneshot::channel();
    let cancelled = Mutex::new(Some(cancelled));
    let engine = Engine::start(move |_, incoming| {
        let guard = Cancelled(cancelled.lock().expect("lock").take());
        let stuck = stream::pending().map(move |message| {
            let _held = (&guard, &incoming);
            message
        });
        async move { Ok(stuck.boxed()) }
    })
    .await;
    (engine, seen)
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_a_connection_blocked_on_a_stuck_peer_cancels_it() {
    let (engine, cancelled) = stuck_engine().await;
    let session = engine.session();
    let mut connection = within(dial_id(&session, "stuck")).await.expect("connected");
    let payload = vec![0; 8 << 20];
    assert!(fill(&mut connection, &payload).await < payload.len());
    drop(connection);
    within(cancelled)
        .await
        .expect("the peer saw the connection end");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_dropped_connection_does_not_end_the_stream_cleanly() {
    let (report, mut ends) = mpsc::unbounded_channel();
    let engine = Engine::start(move |_, mut incoming| {
        let report = report.clone();
        async move {
            tokio::spawn(async move {
                let first = incoming.message().await.map(|message| message.is_some());
                let end = incoming.message().await.map(|message| message.is_none());
                let _ = report.send((first.is_ok_and(|first| first), end.is_ok()));
            });
            Ok(stream::pending().boxed())
        }
    })
    .await;
    let session = engine.session();
    let mut connection = within(dial_id(&session, "partial"))
        .await
        .expect("connected");
    within(connection.write_all(b"partial"))
        .await
        .expect("written");
    within(connection.flush()).await.expect("handed over");
    drop(connection);
    let (_, clean) = within(ends.recv()).await.expect("the peer saw the end");
    assert!(!clean, "a partial write looked complete");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_peer_that_keeps_the_connection_open_bounds_close() {
    let (engine, _cancelled) = stuck_engine().await;
    let session = engine.session();
    let connection = within(dial_id(&session, "stuck")).await.expect("connected");
    let started = tokio::time::Instant::now();
    let error = within(connection.close())
        .await
        .expect_err("the peer never ends");
    assert!(matches!(error, SocketError::CloseTimeout), "{error:?}");
    assert!(started.elapsed() >= Duration::from_secs(5));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_engines_status_reaches_the_caller() {
    let engine = Engine::start(|id, _| async move {
        match id.as_str() {
            "reject" => Err(Status::unavailable("refused")),
            "late" => Ok(stream::iter([
                Ok(data("output")),
                Ok(close_write()),
                Err(Status::aborted("exit code 3")),
            ])
            .boxed()),
            _ => Ok(stream::iter([Err(Status::aborted("process failed"))]).boxed()),
        }
    })
    .await;
    let session = engine.session();

    let error = within(dial_id(&session, "reject"))
        .await
        .expect_err("refused");
    assert_status(&error, Code::Unavailable, "refused");
    assert_eq!(
        error.to_string(),
        "socket connection aborted: refused (gRPC code 14)"
    );

    let mut connection = within(dial_id(&session, "abort")).await.expect("connected");
    for _ in 0..2 {
        let error = within(connection.read(&mut [0; 8]))
            .await
            .expect_err("aborted");
        assert_eq!(error.kind(), io::ErrorKind::ConnectionAborted);
        assert_status(socket_error(&error), Code::Aborted, "process failed");
    }
    let error = within(connection.close()).await.expect_err("aborted");
    assert_status(&error, Code::Aborted, "process failed");

    // A process can fail after its last output. Only `close` can tell.
    let mut connection = within(dial_id(&session, "late")).await.expect("connected");
    let mut output = String::new();
    within(connection.read_to_string(&mut output))
        .await
        .expect("read");
    assert_eq!(output, "output");
    let error = within(connection.close())
        .await
        .expect_err("the process failed");
    assert_status(&error, Code::Aborted, "exit code 3");
}

#[tokio::test(flavor = "multi_thread")]
async fn writing_after_shutdown_fails_and_an_empty_read_does_not_end_the_stream() {
    let engine = Engine::start(|_, incoming| async { Ok(count(None, incoming)) }).await;
    let session = engine.session();
    let mut connection = within(dial_id(&session, "count")).await.expect("connected");
    assert_eq!(
        within(connection.write(b"")).await.expect("nothing to do"),
        0
    );
    within(connection.shutdown()).await.expect("ended");
    within(connection.shutdown())
        .await
        .expect("ending twice is harmless");
    let error = within(connection.write(b"more")).await.expect_err("ended");
    assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
    assert_eq!(
        within(connection.read(&mut []))
            .await
            .expect("nothing to do"),
        0
    );
    let mut reply = String::new();
    within(connection.read_to_string(&mut reply))
        .await
        .expect("read");
    assert_eq!(reply, "0");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_token_and_a_missing_session_are_reported() {
    let engine = Engine::idle().await;
    let connect = |port, token: &str| {
        let connection = ReqwestLoopbackFactory
            .loopback(
                port,
                SecretString::new(token).expect("non-empty"),
                PATIENCE,
                PropagationEnvironment::for_test(None, None, None),
                None,
            )
            .expect("fixed loopback client construction succeeds");
        let streams = connection.streams();
        SessionHandle::with_streams(Box::new(connection), streams, None, None)
    };
    let session = connect(engine.port, "SECRET_wrong");
    let error = within(dial_id(&session, "any")).await.expect_err("refused");
    assert_status(&error, Code::Unauthenticated, "wrong token");

    let unused = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("fixture port");
    let port = unused.local_addr().expect("fixture address").port();
    drop(unused);
    let session = connect(port, "SECRET_token");
    for error in [
        within(dial_id(&session, "any"))
            .await
            .expect_err("no session"),
        within(listen_id(&session, "any"))
            .await
            .expect_err("no session"),
    ] {
        assert!(matches!(error, SocketError::Transport(_)), "{error:?}");
        assert!(!format!("{error} {error:?}").contains("SECRET"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listener_serves_until_it_is_closed_and_can_be_served_again() {
    let engine = Engine::idle().await;
    let session = engine.session();
    assert_eq!(
        engine.connect("web").await.expect_err("unserved").message(),
        "native socket: no server"
    );

    let server = within(listen_id(&session, "web")).await.expect("listening");
    let error = within(listen_id(&session, "web"))
        .await
        .expect_err("already served");
    assert_status(&error, Code::AlreadyExists, "socket already has a listener");

    let (client, mut replies) = within(engine.connect("web")).await.expect("connected");
    let mut connection = within(server.accept()).await.expect("accepted");
    within(connection.write_all(b"ready"))
        .await
        .expect("written");
    within(connection.shutdown()).await.expect("ended");
    assert_eq!(next(&mut replies).await, Some(data("ready")));
    assert_eq!(next(&mut replies).await, Some(close_write()));

    // The accepted connection outlives its listener, in the direction still open.
    within(server.close()).await.expect("released");
    client.send(data("reply")).await.expect("open");
    drop(client);
    let mut request = String::new();
    within(connection.read_to_string(&mut request))
        .await
        .expect("read");
    assert_eq!(request, "reply");
    assert_eq!(next(&mut replies).await, None);
    drop(connection);

    assert!(engine.listeners.lock().expect("lock").is_empty());
    let again = within(listen_id(&session, "web"))
        .await
        .expect("listening again");
    let (_client, _replies) = within(engine.connect("web")).await.expect("connected");
    within(again.accept()).await.expect("accepted");
    // Both listeners used the one reversed connection.
    assert_eq!(engine.reversed.lock().expect("lock").len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_accepted_connection_ends_normally_when_it_is_dropped() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let server = within(listen_id(&session, "web")).await.expect("listening");
    let (_client, mut replies) = within(engine.connect("web")).await.expect("connected");
    let mut connection = within(server.accept()).await.expect("accepted");
    within(connection.write_all(b"bye")).await.expect("written");
    drop(connection);
    assert_eq!(next(&mut replies).await, Some(data("bye")));
    assert_eq!(next(&mut replies).await, Some(close_write()));
    assert_eq!(next(&mut replies).await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn connections_nobody_accepted_are_refused_and_gone_ones_are_skipped() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let server = within(listen_id(&session, "web")).await.expect("listening");

    let gone = within(engine.connect("web")).await.expect("connected");
    drop(gone);
    let (client, _replies) = within(engine.connect("web")).await.expect("connected");
    client.send(data("here")).await.expect("open");
    // The first client's cancellation can arrive after its connection was accepted, which
    // then reads as ended.
    let mut buffer = [0; 4];
    loop {
        let mut connection = within(server.accept()).await.expect("accepted");
        if within(connection.read_exact(&mut buffer)).await.is_ok() {
            break;
        }
    }
    assert_eq!(&buffer, b"here");

    let (_client, mut waiting) = within(engine.connect("web")).await.expect("connected");
    drop(server);
    let refused = within(waiting.message()).await.expect_err("refused");
    assert_eq!(
        (refused.code(), refused.message()),
        (Code::Unavailable, "native socket: listener closed")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn stalled_accepted_connections_do_not_stop_the_others() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let server = within(listen_id(&session, "web")).await.expect("listening");
    let mut stalled = Vec::new();
    for _ in 0..8 {
        // The application accepts each connection and never reads it.
        let (client, replies) = within(engine.connect("web")).await.expect("connected");
        let connection = within(server.accept()).await.expect("accepted");
        let chunk = data(vec![0; 64 * 1024]);
        while tokio::time::timeout(Duration::from_millis(100), client.send(chunk.clone()))
            .await
            .is_ok()
        {}
        stalled.push((client, replies, connection));
    }
    let (client, _replies) = within(engine.connect("web")).await.expect("connected");
    let mut connection = within(server.accept()).await.expect("accepted");
    client.send(data("through")).await.expect("open");
    let mut buffer = [0; 7];
    within(connection.read_exact(&mut buffer))
        .await
        .expect("read");
    assert_eq!(&buffer, b"through");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_lost_reversed_connection_ends_its_listeners_and_the_next_opens_another() {
    let engine = Engine::idle().await;
    let session = engine.session();
    let server = within(listen_id(&session, "web")).await.expect("listening");
    engine.cut_reversed();
    let error = within(server.accept())
        .await
        .expect_err("the listener ended");
    assert!(matches!(error, SocketError::ListenerClosed), "{error:?}");

    let server = within(listen_id(&session, "other"))
        .await
        .expect("listening");
    let (_client, _replies) = within(engine.connect("other")).await.expect("connected");
    within(server.accept()).await.expect("accepted");
    assert_eq!(engine.reversed.lock().expect("lock").len(), 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_listener_registers_only_once_the_engine_can_call() {
    let engine = Engine::idle().await;
    *engine.unread.lock().expect("lock") = Duration::from_millis(300);
    let session = engine.session();
    let server = within(listen_id(&session, "listener"))
        .await
        .expect("registered after the engine was ready");
    within(server.close()).await.expect("released");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_refused_registration_leaves_the_listener_free() {
    let engine = Engine::idle().await;
    let session = engine.session();
    for _ in 0..2 {
        // The second attempt would report an existing listener if the first left its route.
        let error = within(listen_id(&session, "refused"))
            .await
            .expect_err("refused");
        assert_status(&error, Code::FailedPrecondition, "no such listener");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn closing_the_client_ends_connections_and_listeners() {
    let engine = Engine::start(|_, _| async { Ok(stream::pending().boxed()) }).await;
    let session = engine.session();
    let mut dialled = within(dial_id(&session, "any")).await.expect("connected");
    let server = within(listen_id(&session, "web")).await.expect("listening");
    let (_client, _replies) = within(engine.connect("web")).await.expect("connected");
    let mut accepted = within(server.accept()).await.expect("accepted");

    within(session.close()).await.expect("closed");

    for connection in [&mut dialled, &mut accepted] {
        let error = within(connection.read(&mut [0; 8]))
            .await
            .expect_err("ended");
        assert!(
            matches!(socket_error(&error), SocketError::ClientClosed),
            "{error:?}"
        );
    }
    for error in [
        within(server.accept()).await.map(drop).expect_err("ended"),
        within(dial_id(&session, "any"))
            .await
            .map(drop)
            .expect_err("closed"),
        within(listen_id(&session, "web"))
            .await
            .map(drop)
            .expect_err("closed"),
    ] {
        assert!(matches!(error, SocketError::ClientClosed), "{error:?}");
    }
}

/// A caller's own connection, which carries only GraphQL.
struct Injected;

#[async_trait::async_trait]
impl EngineConnection for Injected {
    async fn execute(&self, _: RawRequest) -> Result<RawResponse, EngineConnectionError> {
        Ok(RawResponse::new(ResponseData::Null))
    }

    async fn close(&self) -> Result<(), EngineConnectionError> {
        Ok(())
    }

    fn abort(&self) {}
}

#[tokio::test]
async fn a_callers_own_connection_has_no_sockets() {
    let session = SessionHandle::new(Box::new(Injected), None, None);
    let local = TcpListener::bind("127.0.0.1:0").await.expect("local port");
    for error in [
        dial_id(&session, "any")
            .await
            .map(drop)
            .expect_err("unsupported"),
        listen_id(&session, "any")
            .await
            .map(drop)
            .expect_err("unsupported"),
        forward_id(local, &session, "any")
            .await
            .expect_err("unsupported"),
    ] {
        assert!(matches!(error, SocketError::Unsupported), "{error:?}");
    }
}

/// Echoes each connection until its client ends it.
async fn echo_engine() -> Engine {
    Engine::start(|id, incoming| async move {
        if id == "down" {
            return Err(Status::unavailable("refused"));
        }
        Ok(incoming.boxed())
    })
    .await
}

#[tokio::test(flavor = "multi_thread")]
async fn forward_serves_each_client_until_it_is_dropped() {
    let engine = echo_engine().await;
    let session = engine.session();
    let local = TcpListener::bind("127.0.0.1:0").await.expect("local port");
    let address = local.local_addr().expect("local address");
    let forwarding = tokio::spawn({
        let session = session.clone();
        async move { forward_id(local, &session, "echo").await }
    });

    let mut first = TcpStream::connect(address).await.expect("connected");
    let mut buffer = [0; 3];
    within(first.write_all(b"one")).await.expect("written");
    within(first.read_exact(&mut buffer)).await.expect("read");
    assert_eq!(&buffer, b"one");

    let mut second = TcpStream::connect(address).await.expect("connected");
    within(second.write_all(b"two")).await.expect("written");
    within(second.shutdown()).await.expect("ended");
    let mut reply = String::new();
    within(second.read_to_string(&mut reply))
        .await
        .expect("read");
    assert_eq!(reply, "two");

    within(first.write_all(b"yes"))
        .await
        .expect("still connected");
    within(first.read_exact(&mut buffer)).await.expect("read");
    assert_eq!(&buffer, b"yes");

    forwarding.abort();
    // The system can report the end of a connection cut with data in flight as a reset.
    let end = within(first.read(&mut buffer)).await;
    assert!(matches!(end, Ok(0) | Err(_)), "{end:?}");
    assert!(
        TcpStream::connect(address).await.is_err(),
        "the port is still open"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn forward_outlives_a_failed_connection_and_ends_with_the_client() {
    let engine = echo_engine().await;
    let session = engine.session();
    let local = TcpListener::bind("127.0.0.1:0").await.expect("local port");
    let address = local.local_addr().expect("local address");
    let forwarding = tokio::spawn({
        let session = session.clone();
        async move { forward_id(local, &session, "down").await }
    });
    for _ in 0..2 {
        let mut refused = TcpStream::connect(address).await.expect("accepted locally");
        let end = within(refused.read(&mut [0; 8])).await;
        assert!(matches!(end, Ok(0) | Err(_)), "{end:?}");
    }
    within(session.close()).await.expect("closed");
    let _ = TcpStream::connect(address).await.expect("accepted locally");
    let error = within(forwarding)
        .await
        .expect("no panic")
        .expect_err("the client is closed");
    assert!(matches!(error, SocketError::ClientClosed), "{error:?}");
}
