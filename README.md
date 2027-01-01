# Rust SDK for Dagger

[![Build status](https://badge.buildkite.com/1c19045900aa4fa682a5abe778c6aacd38caa9770ca8b7a90b.svg?branch=main)](https://buildkite.com/tokeira/dagger-rust-sdk)
[![crates.io](https://img.shields.io/crates/v/tokeira-dagger-sdk)](https://crates.io/crates/tokeira-dagger-sdk)
[![docs.rs](https://img.shields.io/docsrs/tokeira-dagger-sdk)](https://docs.rs/tokeira-dagger-sdk)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![MSRV 1.101.0](https://img.shields.io/badge/MSRV-1.101.0-orange?logo=rust)](Cargo.toml)
[![Dagger v1.0.1 or later](https://img.shields.io/badge/Dagger-v1.0.1%20or%20later-informational)](https://github.com/dagger/dagger/tree/v1.0.1)
[![Built with Codex & Claude](https://img.shields.io/badge/built%20with-Codex%20%26%20Claude-blueviolet)](#built-with-claude)

Rust SDK for [Dagger](https://dagger.io), maintained by Tokeira. Not affiliated with
Dagger, Inc.

This workspace contains the SDK, its code generator, module-authoring runtime,
module-client generator, and engine integration. The current SDK version is `0.10.0`.
Its bindings target the Dagger `v1.0.1` API, and it runs on a `v1.0.1` or
a later 1.x engine, as [Engine compatibility](#engine-compatibility) describes.

Application users normally depend on [`tokeira-dagger-sdk`](crates/dagger-sdk). The client is
owned and asynchronous: it supports generated and raw GraphQL operations,
caller-supplied connections, exact CLI provisioning, existing `dagger run` sessions,
typed failures, diagnostics, W3C context propagation, and explicit shared shutdown.

A CI pipeline is an ordinary Rust program. This one gates a change on formatting, lints,
and tests: the three checks run concurrently in containers on a pinned toolchain, Cargo's
downloads and builds stay cached between runs, and a failing check fails the run with the
tool's own output.

```rust
use std::process::ExitCode;

use dagger_sdk::{Container, HostDirectoryOpts, Query, QueryError};

/// Every check runs on one toolchain, pinned like the project's `rust-toolchain.toml`.
const RUST_IMAGE: &str = "rust:1.101.0-bookworm";

// The gate a change must pass. Each check is one Cargo subcommand with a target
// directory of its own, so the checks run concurrently without waiting on Cargo's
// build lock.
const FMT: &[&str] = &["fmt", "--all", "--check"];
const CLIPPY: &[&str] = &["clippy", "--all-targets", "--locked", "--", "-Dwarnings"];
const TEST: &[&str] = &["test", "--locked"];

#[tokio::main]
async fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let project = std::env::args().nth(1).unwrap_or_else(|| ".".to_owned());
    let client = dagger_sdk::connect().await?;
    let workspace = rust_workspace(&client.query(), &project);

    // The first failing check ends the run.
    let checks = tokio::try_join!(
        cargo(&workspace, FMT),
        cargo(&workspace, CLIPPY),
        cargo(&workspace, TEST),
    );
    client.close().await?;

    match checks {
        Ok(_) => Ok(ExitCode::SUCCESS),
        Err(QueryError::Exec { error, .. }) => {
            // A failed check fails the run with the tool's own output, as a CI log should.
            eprintln!("{} failed:", error.command().unwrap_or_default().join(" "));
            eprintln!("{}", error.stdout().unwrap_or_default());
            eprintln!("{}", error.stderr().unwrap_or_default());
            Ok(ExitCode::FAILURE)
        }
        Err(error) => Err(error.into()),
    }
}

/// The project on the pinned toolchain, with Cargo's downloads and builds cached
/// between runs.
fn rust_workspace(client: &Query, project: &str) -> Container {
    let source = client.host().directory_opts(
        project,
        &HostDirectoryOpts::default().with_exclude(vec!["target/"]),
    );
    let registry = client.cache_volume("cargo-registry");
    let targets = client.cache_volume("cargo-target");
    client
        .container()
        .from(RUST_IMAGE)
        .with_exec(vec!["rustup", "component", "add", "clippy", "rustfmt"])
        .with_mounted_cache("/usr/local/cargo/registry", registry)
        .with_mounted_cache("/cargo-target", targets)
        .with_mounted_directory("/src", source)
        .with_workdir("/src")
}

/// Runs one Cargo subcommand in the workspace, in a target directory of its own.
async fn cargo(workspace: &Container, args: &[&str]) -> Result<Container, QueryError> {
    let mut command = vec!["cargo"];
    command.extend_from_slice(args);
    workspace
        .with_env_variable("CARGO_TARGET_DIR", format!("/cargo-target/{}", args[0]))
        .with_exec(command)
        .sync()
        .await
}
```

The program is [`crates/dagger-sdk/examples/ci-checks.rs`](crates/dagger-sdk/examples/ci-checks.rs).
Run it from this directory against any Cargo project:

```bash
cargo run -p tokeira-dagger-sdk --example ci-checks -- path/to/project
```

Applications depend on `tokeira-dagger-sdk` from crates.io, and code names it
`dagger_sdk`. [`crates/dagger-sdk/README.md`](crates/dagger-sdk/README.md) covers
installation and application usage.

| Capability | Current boundary |
| --- | --- |
| Client API | Generated Core types and raw GraphQL over one owned asynchronous session |
| Sockets | Live connections to services, processes, and host sockets, and from containers to the program that runs them |
| Credentials | Registry and Git credentials that the program looks up when the engine needs them |
| Connection safety | Engine floor and API-view checks, checksum-verified CLI downloads, loopback-only authenticated transport, and credential-safe diagnostics |
| Module support | Typed authoring attributes, descriptor generation, registration, dispatch, cancellation, and single-result publication |
| Module clients | `dagger module client add` gives a Cargo package a typed client for each module it names, on the package's own session, and gives a module its dependencies |
| Runtime | Installs on stock Dagger engines as an SDK module and builds its SDK content from its own commit |

Module authors should start with [`docs/module-authoring.md`](docs/module-authoring.md).
To call a module from a Cargo package, read [`docs/client-generation.md`](docs/client-generation.md).
[`docs/architecture.md`](docs/architecture.md) records ownership and safety boundaries, while
[`CONTRIBUTING.md`](CONTRIBUTING.md) and [`docs/maintaining.md`](docs/maintaining.md) contain the
pinned development and maintenance procedures.

The same work can ship as a Dagger module, which any CI runner, or a developer's machine,
calls with one command. This module tests a service against a disposable PostgreSQL database,
builds it into a minimal image that runs as a non-root user, and publishes the image with the
registry password passed as a secret. It also has a reviewer for each change: its agent
function, `reviewer`, gives a conversation the review standards and the module's functions
as tools, less `publish` and `review`:

<!-- The ci module's acceptance runs the module below as written. -->

```rust
//! CI for the `api` service: tests against a real database, a minimal image, and a
//! reviewer for each change.

// Generated by `dagger generate`; regenerate after changing exported items.
pub mod dagger_generated;

use dagger_generated::ModuleContext;
use dagger_sdk::{
    Container, Directory, Llm, LlmWithToolsOpts, ModuleError, Query, QueryLlmOpts, Secret,
    Workspace,
};

/// Every step builds on one toolchain, pinned like the service's `rust-toolchain.toml`.
const RUST_IMAGE: &str = "rust:1.101.0-bookworm";

/// What the reviewer holds each change to.
const STANDARDS: &str = "You review changes to the api service before they merge. \
    Read the change with `diff` and the files around it with `file`, and run `test` \
    when the change touches code. Check that the change is correct, tested and \
    documented. End with APPROVE or REQUEST CHANGES alone on the last line.";

#[dagger_sdk::object(root, rename = "Ci")]
pub struct Ci {
    #[dagger(state)]
    change: Option<String>,
}

#[dagger_sdk::methods]
impl Ci {
    #[dagger(constructor, rename = "ci")]
    pub fn new(
        #[dagger(doc = "URL of the change to review, such as a pull request's diff.")]
        change: Option<String>,
    ) -> Ci {
        Ci { change }
    }

    /// Runs the test suite against a disposable PostgreSQL service.
    #[dagger(function)]
    pub async fn test(
        &self,
        #[dagger(context)] context: ModuleContext,
        #[dagger(default_path = "/", ignore = ["**/target"])] source: Directory,
    ) -> Result<String, ModuleError> {
        let dag = context.query();
        let postgres = dag
            .container()
            .from("postgres:17")
            .with_env_variable("POSTGRES_PASSWORD", "ci")
            .with_exposed_port(5432)
            .as_service();
        let report = toolchain(dag, source)
            .with_service_binding("db", postgres)
            .with_env_variable("DATABASE_URL", "postgres://postgres:ci@db:5432/postgres")
            .with_exec(vec!["cargo", "test", "--locked"])
            .stdout()
            .await?;
        Ok(report)
    }

    /// Builds the release binary into a minimal image that runs as a non-root user.
    #[dagger(function)]
    pub fn build(
        &self,
        #[dagger(context)] context: ModuleContext,
        #[dagger(default_path = "/", ignore = ["**/target"])] source: Directory,
    ) -> Container {
        let dag = context.query();
        let api = toolchain(dag, source)
            .with_exec(vec!["cargo", "build", "--release", "--locked"])
            .file("target/release/api");
        dag.container()
            .from("gcr.io/distroless/cc-debian12:nonroot")
            .with_file("/usr/local/bin/api", api)
            .with_entrypoint(vec!["/usr/local/bin/api"])
    }

    /// Publishes the image and returns its digest-pinned reference.
    #[dagger(function)]
    pub async fn publish(
        &self,
        #[dagger(context)] context: ModuleContext,
        #[dagger(default_path = "/", ignore = ["**/target"])] source: Directory,
        address: String,
        username: String,
        password: Secret,
    ) -> Result<String, ModuleError> {
        let reference = self
            .build(context, source)
            .with_registry_auth(&address, username, password)
            .publish(&address)
            .await?;
        Ok(reference)
    }

    /// Gives a conversation the standards a change must meet, and the module's functions
    /// as tools, less `publish` and `review`.
    #[dagger(function, role = "agent")]
    pub fn reviewer(&self, base: Llm, #[dagger(context)] context: ModuleContext) -> Llm {
        let tools = LlmWithToolsOpts::default().with_except(vec!["publish", "review"]);
        base.with_tools_opts(context.current_node(), &tools)
            .with_system_prompt(STANDARDS)
    }

    /// The change under review as a unified diff: the one at the module's URL, or else the
    /// workspace's uncommitted changes.
    #[dagger(function)]
    pub async fn diff(
        &self,
        #[dagger(context)] context: ModuleContext,
        ws: Workspace,
    ) -> Result<String, ModuleError> {
        let patch = match &self.change {
            Some(url) => context.query().http(url),
            None => ws.git().uncommitted().as_patch(),
        };
        Ok(patch.contents().await?)
    }

    /// One file of the workspace, such as one that the change touches.
    #[dagger(function)]
    pub async fn file(&self, ws: Workspace, path: String) -> Result<String, ModuleError> {
        Ok(ws.file(path).contents().await?)
    }

    /// Asks the reviewer whether the change can merge, and fails unless it approves.
    #[dagger(function)]
    pub async fn review(
        &self,
        #[dagger(context)] context: ModuleContext,
        ws: Workspace,
        #[dagger(doc = "Model to use instead of the configured default.")] model: Option<String>,
    ) -> Result<String, ModuleError> {
        let mut opts = QueryLlmOpts::default();
        opts.model = model;
        let conversation = context.query().llm_opts(&opts).with_workspace(ws);
        let review = self
            .reviewer(conversation, context)
            .with_prompt("Review the change.")
            .r#loop()
            .last_reply()
            .await?;
        // Only a last line that is APPROVE, bold or plain, approves: a reply that ends
        // "I cannot APPROVE this", or without a verdict, fails the review.
        let last = review.lines().rev().find(|line| !line.trim().is_empty());
        let verdict = last.map(|line| line.trim_matches(|c: char| !c.is_alphanumeric()));
        if verdict == Some("APPROVE") {
            Ok(review)
        } else {
            Err(ModuleError::new(review))
        }
    }
}

/// The source on the pinned toolchain, with Cargo's downloads cached between runs.
fn toolchain(dag: &Query, source: Directory) -> Container {
    let registry = dag.cache_volume("cargo-registry");
    dag.container()
        .from(RUST_IMAGE)
        .with_mounted_cache("/usr/local/cargo/registry", registry)
        .with_directory("/src", source)
        .with_workdir("/src")
}
```

In a workspace with the Rust SDK installed from `github.com/tokeira/dagger-rust-sdk/runtime`,
create the module with `dagger module init rust --name ci`, replace its `src/lib.rs` with
the code above, and run `dagger generate`. Each function's `source` defaults to the
workspace, so a CI job names only what changes:

```bash
dagger call ci test
dagger call ci publish --address=ghcr.io/your-org/api:1.0.0 \
  --username=ci-bot --password=env://REGISTRY_TOKEN
dagger call ci --change=https://github.com/your-org/api/pull/42.diff review
```

`review` has the reviewer review a pull request's diff and fails unless it approves. It uses
the model that `dagger` is configured with, for example through `ANTHROPIC_API_KEY` in the
environment, or the one that `--model` names. On a developer's machine, `dagger agent` opens
a conversation with the same reviewer, which then reviews the workspace's uncommitted
changes. A review adds to the tests and to a person's review but cannot replace them,
because a pull request can carry text written to steer the model. Like `Function.withAgent`,
the agent role is experimental in Dagger.

The application examples under [`examples`](examples) each have their own
manifest; their exact commands are listed in [`examples/README.md`](examples/README.md).

## Sockets

A program can connect to what its containers serve, and containers can connect to the
program that runs them. The engine carries each connection, so neither needs a port of the
host. Here a container reports to the program while it works:

```rust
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
let host = query.service().with_endpoint("reports", port);
query
    .container()
    .from("alpine:3.22")
    .with_service_binding("reports", host)
    .with_exec(vec!["sh", "-c", WORK])
    .sync()
    .await?;
```

The whole program is
[`crates/dagger-sdk/examples/sockets.rs`](crates/dagger-sdk/examples/sockets.rs). The
[`socket` module's documentation](https://docs.rs/tokeira-dagger-sdk/latest/dagger_sdk/socket/)
also covers connecting to a service or a process, and giving a socket a local port. A
module's object can serve a socket too, as
[`docs/module-authoring.md`](docs/module-authoring.md#sockets) describes.

## Private registries and repositories

A program can use a private registry without putting its password in the pipeline. The
engine asks the program for a credential when the registry demands one, and the program
looks it up then:

```rust
let listener = query.socket_listener().await?;
let server = registry_auth::serve(&listener, |request| async move {
    if request.host != "registry.example.com" || request.push {
        return Err("no credential for this registry".into());
    }
    Ok(Credential::new("ci", short_lived_token().await?))
})
.await?;

let provider = query.container_registry_auth_provider(listener.socket());
let options = ContainerFromOpts::default().with_registry_auth_provider(provider.into());
let image = query
    .container()
    .from_opts("registry.example.com/team/base:v1", &options);
```

Publishing takes the same provider. The
[`registry_auth` module's documentation](https://docs.rs/tokeira-dagger-sdk/latest/dagger_sdk/registry_auth/)
has the whole program, and
[`git_http_auth`](https://docs.rs/tokeira-dagger-sdk/latest/dagger_sdk/git_http_auth/) does
the same for Git over HTTP.

## Engine compatibility

Each SDK release compiles its bindings against the API view of one Dagger release, its
target, which for this one is `v1.0.1`. From `v1.0.0-beta.22`, each Dagger release
has an API view of its own and keeps serving the views of earlier releases, so the SDK
runs on an engine of its target release and on any later 1.x engine that serves the
target's view.

- A module selects its view with `engineVersion` in its `dagger-module.toml`.
  `dagger module init` writes the SDK's target, `engineVersion = "v1.0.1"`, and
  the module keeps it until it moves to an SDK release with another target.
- A client gets the view of the Dagger CLI release that opened its session. The CLI that
  the SDK provisions is always its target release. Under `dagger run`, it is the CLI
  running the command, which must therefore be the target release too.
- Before it uses a session, the SDK asks the engine for its release and for the view it
  serves. It refuses an engine older than the target with `EngineTooOld`, an engine of
  another major version with `VersionMismatch`, and another view with `ViewMismatch`,
  whose message says how a module and a client select their view. An engine whose release
  carries no clean revision is `Unverified`, which `allow_unverified_compatibility`
  waives; nothing waives the other three.
- `dagger generate` refuses a schema that states another view, and names the
  `engineVersion` to declare, or, on an engine older than the target, the release to
  upgrade to. A later engine's copy of the target's view can reword documentation, add
  deprecations, and add fields and optional arguments that the SDK does not bind: the
  generated files stay current. Generation refuses a change to anything the SDK binds,
  such as a removed or retyped field, a changed default, or a new enum value.

The acceptance runs on a stock `v1.0.1` engine, and on that engine reporting
itself as `v1.0.2` while it serves the `v1.0.1` view, as
[`docs/ci.md`](docs/ci.md) describes. Changes that a later release makes outside the API
view, such as to how it runs modules, show only on that release's own engine.

## Development and releases

Development is engine-free and Rust-first: Cargo checks, generated-file checks, and the
runtime's direct Go tests run without an engine. Add a focused engine-backed regression
only when the direct production harness cannot represent the boundary. CI runs the same
gates through this repository's own Rust Dagger module, as [`docs/ci.md`](docs/ci.md)
describes. Runtime changes and every release are proven on a stock engine of the target
release, and on that engine reporting a later release, as
[`docs/engine-integration.md`](docs/engine-integration.md) describes, and the module runs
that acceptance too.

A release publishes `tokeira-dagger-sdk-macros` and then `tokeira-dagger-sdk` to
crates.io at one version and tags the commit, and the runtime installs from that tag.
[`docs/maintaining.md`](docs/maintaining.md) covers the procedure and the release
identity.

## Built with Claude

Going forward, the overwhelming majority of contributions to this SDK will come from
[Claude](https://www.anthropic.com/claude), the AI model made by
[Anthropic](https://www.anthropic.com), working through
[Claude Code](https://claude.com/claude-code). The maintainer directs the work, reviews
every change, and approves every merge and release.

Commits credit every agent that took part with a `Co-authored-by` or `Assisted-by`
trailer, such as `Co-authored-by: Claude <noreply@anthropic.com>`, and pull requests name
them, as [`AGENTS.md`](AGENTS.md) sets out. Earlier work in this history credits Codex and
Kiro in the same way.

## License

Licensed under the [Apache License, Version 2.0](LICENSE). The SDK derives from the Rust
SDK in the [Dagger repository](https://github.com/dagger/dagger); [`NOTICE`](NOTICE) carries
its attribution.
