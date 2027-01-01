//! Follows a container's work from the program that runs it, over a socket.
//!
//! The container reports each step to `reports:9000`, and this program prints the report
//! while the container still runs. The engine carries the connection, so no port of the
//! host is opened.
//!
//! Run it with `cargo run -p tokeira-dagger-sdk --example sockets`.

use std::error::Error;

use dagger_sdk::socket;
use tokio::io::{AsyncBufReadExt, BufReader};

/// Three steps, each reported as soon as it is done.
const WORK: &str = "for step in fetch build test; do sleep 1; echo \"$step is done\"; done \
                    | nc reports 9000";

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let client = dagger_sdk::connect().await?;
    let query = client.query();

    // This program answers the connections to the listener's socket.
    let listener = query.socket_listener().await?;
    let server = socket::listen(&listener).await?;
    let reports = tokio::spawn(async move {
        let mut lines = BufReader::new(server.accept().await?).lines();
        while let Some(line) = lines.next_line().await? {
            println!("{line}");
        }
        Ok::<_, Box<dyn Error + Send + Sync>>(())
    });

    // A container reaches that socket as a port of the host `reports`.
    let port = listener.socket().as_service_endpoint().with_tcp_port(9000);
    let host = query.service().with_endpoint(port, "reports");
    query
        .container()
        .from("alpine:3.22")
        .with_service_binding("reports", host)
        .with_exec(vec!["sh", "-c", WORK])
        .sync()
        .await?;

    reports.await??;
    client.close().await?;
    Ok(())
}
