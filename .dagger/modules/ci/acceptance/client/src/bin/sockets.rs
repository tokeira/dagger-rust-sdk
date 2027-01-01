//! Socket acceptance: connections to containers, and from containers to this process.
//!
//! The cases follow `socket_connect_test.go` and `socket_listen_test.go` in core/integration of
//! the target release. None opens a port of the host but the forwarded one.

use std::error::Error;
use std::time::Duration;

use dagger_sdk::socket::{self, SocketError};
use dagger_sdk::{Container, ContainerAsStdioServerOpts, Query, Socket};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

type Outcome = Result<(), Box<dyn Error>>;

#[tokio::main]
async fn main() -> Outcome {
    let client = dagger_sdk::connect().await?;
    let query = client.query();
    let version = query.version().await?;
    let alpine = query.container().from("alpine:3.22");

    services(&alpine).await?;
    processes(&alpine).await?;
    stalled(&alpine).await?;
    listeners(&query, &alpine).await?;
    registrations(&query).await?;
    forwarded(&alpine).await?;

    client.close().await?;
    println!("ACCEPTANCE-SOCKETS-OK {version}");
    Ok(())
}

/// A server that talks over the standard input and output of `command`.
fn process(alpine: &Container, command: &[&str]) -> Socket {
    let args = command.iter().map(|&arg| arg.to_owned()).collect();
    alpine
        .as_stdio_server_opts(&ContainerAsStdioServerOpts::default().with_args(args))
        .socket()
}

/// Writes `request` to a new connection, ends it, and returns the whole answer.
async fn exchange(socket: &Socket, request: &str) -> Result<String, Box<dyn Error>> {
    let mut connection = socket::dial(socket).await?;
    connection.write_all(request.as_bytes()).await?;
    connection.shutdown().await?;
    let mut answer = String::new();
    connection.read_to_string(&mut answer).await?;
    connection.close().await?;
    Ok(answer)
}

fn expect(case: &str, actual: &str, expected: &str) -> Outcome {
    if actual == expected {
        Ok(())
    } else {
        Err(format!("{case}: got {actual:?}, not {expected:?}").into())
    }
}

/// Checks that `outcome` failed with the engine's message `text`.
fn refused<T>(case: &str, outcome: Result<T, SocketError>, text: &str) -> Outcome {
    match outcome {
        Err(SocketError::Status { message, .. }) if message.contains(text) => Ok(()),
        Err(error) => Err(format!("{case}: failed with {error:?}, not {text:?}").into()),
        Ok(_) => Err(format!("{case}: succeeded").into()),
    }
}

/// The engine starts a service for the connection to its port.
async fn services(alpine: &Container) -> Outcome {
    let echo = alpine
        .with_exposed_port(7000)
        .with_default_args(vec!["nc", "-lk", "-p", "7000", "-e", "cat"])
        .as_service();
    let answer = exchange(&echo.endpoint_by_port(7000).socket(), "through a port").await?;
    expect("a service's port", &answer, "through a port")
}

/// The engine starts a process for each connection, and its failure aborts the connection.
async fn processes(alpine: &Container) -> Outcome {
    let capitals = process(alpine, &["tr", "a-z", "A-Z"]);
    expect("a process", &exchange(&capitals, "hello").await?, "HELLO")?;

    let failing = process(alpine, &["sh", "-c", "echo partial; exit 3"]);
    let mut connection = socket::dial(&failing).await?;
    let mut output = Vec::new();
    let read = connection.read_to_end(&mut output).await;
    expect("a failing process", &String::from_utf8(output)?, "partial\n")?;
    match (read, connection.close().await) {
        (_, Err(SocketError::Status { .. })) => Ok(()),
        outcome => Err(format!("a failing process: ended with {outcome:?}").into()),
    }
}

/// A process that never reads blocks its writer, and nothing else in the session.
async fn stalled(alpine: &Container) -> Outcome {
    let mut stuck = socket::dial(&process(alpine, &["sleep", "600"])).await?;
    let payload = vec![0; 16 << 20];
    let write = tokio::time::timeout(Duration::from_secs(2), stuck.write_all(&payload)).await;
    if write.is_ok() {
        return Err("a stalled process: 16 MiB went to a process that reads nothing".into());
    }
    let echo = process(alpine, &["cat"]);
    expect("beside a stalled process", &exchange(&echo, "through").await?, "through")?;
    drop(stuck);
    expect("after a stalled process", &exchange(&echo, "again").await?, "again")
}

/// Containers reach two listeners of this process, by port and by Unix socket.
async fn listeners(query: &Query, alpine: &Container) -> Outcome {
    let mut sockets = Vec::new();
    for reply in ["one", "two"] {
        let listener = query.socket_listener().await?;
        let server = socket::listen(&listener).await?;
        tokio::spawn(async move {
            while let Ok(mut connection) = server.accept().await {
                tokio::spawn(async move {
                    let mut request = String::new();
                    connection.read_to_string(&mut request).await?;
                    connection.write_all(format!("{reply}:{request}").as_bytes()).await?;
                    connection.shutdown().await
                });
            }
        });
        sockets.push(listener.socket());
    }
    let host = query
        .service()
        .with_endpoint(sockets[0].as_service_endpoint().with_tcp_port(8000), "one")
        .with_endpoint(sockets[1].as_service_endpoint().with_tcp_port(8001), "two");
    let script = "for target in 'host 8000' 'host 8001' 'local:/run/two.sock' 'host 8000'; do \
                  printf a | nc -w 10 $target; echo; done";
    let output = alpine
        .with_service_binding("host", host)
        .with_unix_socket("/run/two.sock", sockets[1].clone())
        .with_exec(vec!["sh", "-ec", script])
        .stdout()
        .await?;
    expect("containers", &output, "one:a\ntwo:a\ntwo:a\none:a\n")
}

/// A listener has one server at a time, and its socket none once that server is closed.
async fn registrations(query: &Query) -> Outcome {
    let listener = query.socket_listener().await?;
    let socket = listener.socket();
    refused("an unserved socket", socket::dial(&socket).await, "no server")?;

    let server = socket::listen(&listener).await?;
    refused("a second server", socket::listen(&listener).await, "already has a listener")?;
    let mut client = socket::dial(&socket).await?;
    let mut accepted = server.accept().await?;
    // The server ends its direction first, and still reads the client's answer.
    accepted.write_all(b"ready").await?;
    accepted.shutdown().await?;
    let mut text = String::new();
    client.read_to_string(&mut text).await?;
    expect("the server's half", &text, "ready")?;

    // An accepted connection outlives its server.
    server.close().await?;
    client.write_all(b"reply").await?;
    client.shutdown().await?;
    text.clear();
    accepted.read_to_string(&mut text).await?;
    expect("the client's half", &text, "reply")?;
    client.close().await?;

    refused("a closed server", socket::dial(&socket).await, "no server")?;
    socket::listen(&listener).await?.close().await?;
    Ok(())
}

/// A local port leads to a socket until the forwarding is dropped.
async fn forwarded(alpine: &Container) -> Outcome {
    let local = TcpListener::bind("127.0.0.1:0").await?;
    let address = local.local_addr()?;
    let echo = process(alpine, &["cat"]);
    let clients = async {
        let mut first = TcpStream::connect(address).await?;
        first.write_all(b"one").await?;
        let mut buffer = [0; 3];
        first.read_exact(&mut buffer).await?;
        expect("the first client", &String::from_utf8_lossy(&buffer), "one")?;

        let mut second = TcpStream::connect(address).await?;
        second.write_all(b"two").await?;
        second.shutdown().await?;
        let mut answer = String::new();
        second.read_to_string(&mut answer).await?;
        expect("the second client", &answer, "two")
    };
    tokio::select! {
        outcome = socket::forward(local, &echo) => outcome?,
        outcome = clients => outcome?,
    }
    match TcpStream::connect(address).await {
        Err(_) => Ok(()),
        Ok(_) => Err("the forwarded port outlived the forwarding".into()),
    }
}
