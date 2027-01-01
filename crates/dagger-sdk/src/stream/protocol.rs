//! The wire contract of Dagger's `dagger.stream.v1` services.
//!
//! The definitions mirror `sdk/go/engineconn/streams/stream.proto` and the constants beside
//! it at the target release. They are written by hand, so that building the SDK needs no
//! protobuf compiler; field numbers and names must stay those of the engine.

use prost::bytes::Bytes;
use tonic::codegen::http::uri::PathAndQuery;

/// Names the object a call is for: a `Socket` toward the engine, a `SocketListener` toward
/// this process.
pub(crate) const OBJECT_ID_HEADER: &str = "dagger-object-id";
/// The response header that says a connection is open.
pub(crate) const CONNECTED_HEADER: &str = "dagger-socket-connected";

/// The path whose upgrade turns a connection around, so that the engine calls this process.
pub(crate) const REVERSE_PATH: &str = "/socketServer";
/// The protocol both sides name in that upgrade.
pub(crate) const REVERSE_PROTOCOL: &str = "dagger-socket-v1";
/// The response header that names the reversed connection to `SocketListener.Listen`.
pub(crate) const SERVER_ID_HEADER: &str = "dagger-socket-server";

/// `Socket.Connect`: the engine serves it for its sockets, and this process for its
/// listeners.
pub(crate) const CONNECT: &str = "/dagger.stream.v1.Socket/Connect";
const LISTEN: &str = "/dagger.stream.v1.SocketListener/Listen";

pub(crate) fn connect_path() -> PathAndQuery {
    PathAndQuery::from_static(CONNECT)
}

pub(crate) fn listen_path() -> PathAndQuery {
    PathAndQuery::from_static(LISTEN)
}

/// Bytes of one connection.
#[derive(Clone, PartialEq, prost::Message)]
pub(crate) struct ConnectionData {
    #[prost(bytes = "bytes", tag = "1")]
    pub(crate) data: Bytes,
    /// Set only by the side that serves the connection: its peer reads the end of the
    /// stream, but can still write.
    #[prost(bool, tag = "2")]
    pub(crate) close_write: bool,
}

/// Registers a listener with the reversed connection that serves it.
#[derive(Clone, PartialEq, prost::Message)]
pub(crate) struct ListenRequest {
    #[prost(string, tag = "1")]
    pub(crate) listener_id: String,
    #[prost(string, tag = "2")]
    pub(crate) server_id: String,
}

/// The engine's answer once it routes connections to the listener.
#[derive(Clone, PartialEq, prost::Message)]
pub(crate) struct Listening {}
