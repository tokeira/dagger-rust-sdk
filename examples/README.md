# Rust SDK for Dagger examples

These standalone workspaces consume the local `tokeira-dagger-sdk` crate and exercise
realistic application pipelines. Run commands from the repository root; each program
starts its own SDK client and therefore also works under `dagger run` when an existing
session is desired.

| Example | What it demonstrates | Command |
| --- | --- | --- |
| [CLI](cli/src/main.rs) | Build a Rust CLI in a container and export the binary | `cargo run --locked --manifest-path examples/cli/Cargo.toml` |
| [Backend](backend/src/main.rs) | Build and evaluate an Axum service image | `cargo run --locked --manifest-path examples/backend/Cargo.toml` |
| [Frontend](frontend/src/main.rs) | Build and evaluate a Leptos web image | `cargo run --locked --manifest-path examples/frontend/Cargo.toml` |

The smaller API-focused examples packaged inside `dagger-sdk` run with
`cargo run -p tokeira-dagger-sdk --example first-pipeline` and related example names.
[`sockets`](../crates/dagger-sdk/examples/sockets.rs) follows a container's work live, over
a connection from the container to the program.

The backend and frontend examples are build-only by default and make no registry write.
Publishing is deliberately separate: select the `publish` subcommand, provide the complete
`--address`, and add `--allow-publish` to confirm the external write.
