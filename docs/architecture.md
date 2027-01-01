# Rust SDK architecture

The Rust SDK exposes one owned `Client` while keeping source selection, CLI
provisioning, process control, HTTP, propagation, compatibility, and shutdown private.
Generated bindings and raw GraphQL share the same session lease, so no generated
handle can outlive or bypass the client's lifecycle state.

## Workspace ownership

- `crates/dagger-sdk` owns the public client, generated bindings, module runtime
  bridges, implicit connector, raw GraphQL values, diagnostics, errors, and session
  lifecycle. It is published as `tokeira-dagger-sdk`, one of exactly two public packages.
- `crates/dagger-sdk-macros`, published as `tokeira-dagger-sdk-macros`, is the
  exact-version procedural-macro companion the SDK re-exports. It owns authoring syntax
  and typed crate-local bridge emission only; it has no runtime dependency on the SDK and
  performs no schema, I/O, engine, or dispatch work.
- `crates/dagger-codegen` is a workspace-private compiler that converts the pinned
  engine schema into Rust source. Generated output is reviewed through fixtures and is
  never edited by hand.
- `crates/dagger-bootstrap` supports code-generation bootstrapping and is not a
  public application dependency. It also owns the package checker that verifies the two
  public archives.
- `crates/dagger-sdk-engine` owns the private, data-only operation compiler, Cargo
  adoption, generated ownership, descriptor, runtime, and protocol contracts used by
  the engine adapter. It is deliberately absent from the public SDK dependency graph.

The public package graph is deliberately closed and acyclic: an application depends on
`tokeira-dagger-sdk`, which pins `tokeira-dagger-sdk-macros` to the same exact version.
Code generation, engine integration, and bootstrap crates cannot enter that graph.

## Module clients

`dagger module client add` records a module as a client of a scope, and the engine hands
each scope's complete client list to the runtime's `generateScope`. The scope is the
nearest directory with a `Cargo.toml`, which the runtime's `findClientRoot` returns. The
work is split across five boundaries.

- The renderer in `dagger-codegen` has a client surface beside the library and the
  module surfaces. From the visible-schema plan of one module's client schema it renders
  that module's client: a `mod.rs` with `Client`, `r#ref`, `load`, and `ClientLoadable`,
  and one file for each type the module owns. Core is never rendered; the bindings name
  Core's types through the package's SDK dependency.
- The package-clients operation in `dagger-sdk-engine` writes a Cargo package's clients
  under `src/dagger_clients/`. It checks every schema against its digest, renders and
  formats every client, sets the package's exact SDK dependency in `Cargo.toml`, and
  checks ownership, all before the first write. Each directory's `.dagger-generated.json`
  records the files written there with their SHA-256. A file is replaced or removed only
  when it begins with the generated marker and still has its recorded hash, so an edited
  file stops generation and a removed client loses only its unchanged files.
- The module-dependencies request in `dagger-sdk-engine` rewrites the `[[dependencies]]`
  tables of a module's `dagger-module.toml` so that they are exactly the scope's clients,
  and leaves the rest of the file as it is written. The module's code is then generated
  as for any module, so a module calls a client's module as a dependency.
- The Go adapter stays data-only. For a package it reads each client's name, address,
  and pin, and its schema through `clientSchemaIntrospectionJson` with the SDK's target
  release as `clientVersion`, mounts the package's `Cargo.toml`, the `Cargo.toml` of
  each directory above it, and `src/dagger_clients/`, and applies the paths the
  operation lists as written or removed. For a module it reads each client's name and
  source, and writes the returned manifest. It never sets a client's engine version, so
  a module keeps the names the engine serves it under.
- `tokeira-dagger-sdk` serves the module at run time. A generated client's builder names
  the module by address and pin, and every builder and handle derived from it carries
  that requirement. Before the first such request, the session sends `serveModule` once
  for each address and pin. Concurrent first requests wait for the one load, and a
  failed load is tried again by the next request.

See [client-generation.md](client-generation.md) for the consumer and maintainer
contract, and the [Dependencies](module-authoring.md#dependencies) section of the module
authoring guide for a module's clients.

## Module authoring and dispatch

Module authoring has one source of intent and two checked interpretations. Thin
procedural attributes preserve ordinary Rust type checking and emit crate-local typed
bridges. The private source compiler reads the same grammar, resolves the complete
Cargo module/type closure, and produces one canonical descriptor. Registration,
introspection, codecs, dispatch, and generated entrypoint assets are all derived from
that descriptor; authors do not maintain a second schema or dispatcher.

Calls enter one generated adapter which snapshots the active `FunctionCall` into a
typed envelope. Registration is selected only by an empty parent name; an empty
function name remains the constructor contract. Invocation validates parent state and
all named arguments before user code runs, re-enters handles through the active shared
session, and elects one value, structured application error, cancellation, panic-safe
failure, or publication failure. State, context, cancellation, telemetry, and result
sinks remain call-local.

Generated module assets carry target, descriptor, input-domain, and ownership digests.
Checked mode compares them directly. A scoped refresh is authorized only by a changed
authoring, consumed-schema, target, or generator identity, and manifest-authorized
publication never adopts unknown user content.

## Connection pipeline

`ClientConfig` construction is pure. `connect_with` consumes it, performs preflight,
and selects exactly one source in this order:

1. a caller-supplied `EngineConnection`;
2. an existing session identified by `DAGGER_SESSION_PORT` and
   `DAGGER_SESSION_TOKEN`;
3. the configured `_EXPERIMENTAL_DAGGER_CLI_BIN`; or
4. the exact CLI release compiled from the checked codegen target.

A present source is authoritative. Invalid existing-session values do not fall through
to a CLI, and an invalid explicit CLI does not trigger a download. The sole compatibility
edge is a checksum-manifest HTTP 403 or 404, which may resolve the canonical `dagger`
executable from the process snapshot captured during preflight.

Caller-supplied connections transfer directly into the shared lifecycle and bypass the
implicit connector. Every other source remains inside an armed pending owner until the
session protocol, transport construction, and target compatibility probe succeed.
An error or cancellation before that transfer uses the same cleanup path.

## Provisioning and cache publication

The compiled release descriptor fixes the version, platform archive, expected member,
and official HTTPS release origin. Provisioning first parses a bounded checksum
manifest, then streams the bounded archive into private temporary state while hashing
every byte. Extraction accepts exactly one regular `dagger` or `dagger.exe` member and
never joins an archive-controlled path to the cache root.

Cache hits are validated without following symlinks and need no network access. Cache
misses download outside the cross-process lock, then lock, revalidate, flush, set native
permissions, and atomically publish. The executable and lock lease remain owned through
spawn so retention cannot replace the file between validation and execution, and end
there, so that clients with sessions of their own can run side by side. Retention runs under the same lock and may remove only older SDK-managed entries; failure is a
non-fatal redacted diagnostic.

## Session control and diagnostics

The SDK starts a CLI with stable Rust SDK labels and a complete projection of validated
configuration. Native executable-busy startup may retry at most ten attempts with
bounded cancellable backoff; every other spawn error is terminal.

The first stdout line is bounded control data containing the session port and token. It
is parsed once and is structurally unable to enter the diagnostic sink. Stderr remains
sealed until the token is registered with the streaming redactor. Subsequent stdout and
stderr are drained independently, delivered in one sink order, and retained only as
bounded redacted tails. A sink error or panic disables that sink without interrupting
protocol work or child reaping.

## Transport, propagation, and compatibility

Implicit transport constructs its endpoint internally from a validated non-zero port.
It dials `127.0.0.1`, sends the session token as the Basic-auth username with an empty
password, ignores proxies, rejects redirects, and transmits each GraphQL operation at
most once. A query can wait minutes for the engine without a byte crossing its
connection, so the connection keeps TCP keepalive as the Go SDK's does, a probe after 15 s
of silence and then every 15 s until 9 go unanswered, and sets no TCP user timeout, which
on Linux would end it after one unanswered probe. Request encoding, HTTP status, response
decoding, GraphQL, and engine-domain failures retain separate typed boundaries.

Each client owns stateless W3C trace-context and baggage propagators. A valid context
from the active `tracing` span takes precedence over the environment captured at
preflight. Context is injected into a new CLI and into each HTTP request without
reading or changing OpenTelemetry's process-global propagator. A module's
`TelemetryContext` holds the same values as text, so the public API names no type of the
OpenTelemetry crates.

Before an implicit connection becomes public, a constant raw query of `version` and
`__schemaVersion` requires a release no older than the compiled target within its major
version, the target's API view, and a clean revision prefix. The compatibility bypass
applies only when that evidence is missing; an older release, another major version, and
another view always fail. A caller-supplied `EngineConnection` remains a complete
abstraction and therefore does not receive this probe.

## Sockets

Connections to sockets use the engine's `dagger.stream.v1` protocol: gRPC over HTTP/2, on
the same loopback port and with the same token and keepalive as the session's GraphQL. The
gRPC library is private to the `stream` module, and the public `socket` module offers only
Tokio's traits and the SDK's own errors.

Each connection to a socket has a TCP connection of its own. The library cannot cancel a
request whose peer stopped reading: the request would stay open, and hold its share of a
connection it had in common with others. Closing its own TCP connection always ends it, and
a stalled peer never slows another connection.

To serve, the SDK opens one connection to the session, which the engine then uses in
reverse, as the client of a gRPC server inside this process. All the session's listeners
share it, and a listener that starts after it was lost opens another. The SDK registers no
listener before the engine has started HTTP/2 on it, because a call that the engine makes
earlier than that can break the connection. Its flow-control window as a whole is larger
than any number of streams can fill, so a connection that the application does not read
holds back only its own sender.

The engine asks for registry and Git credentials on the same connection, as unary calls to
the listener that the provider was made from. A server answers one kind of request: a
listener that accepts connections refuses credential requests, and the reverse. The engine
learns that a lookup failed and not why, because the reason could contain a secret.

Every connection and server holds a lease on the session, as generated handles do, and
closing the client ends them all before the session itself closes. A caller-supplied
`EngineConnection` carries GraphQL alone, so sockets report that they are unsupported.

## Shared shutdown

Every `Client`, `QueryBuilder`, and generated handle owns an application lease on one
`SharedSession`. Close has one `Open -> Closing` election and one immutable terminal
result shared by all callers. Requests admitted after close fail before transport;
already-admitted requests either finish or report interruption.

For an SDK-owned CLI, explicit close first closes stdin, waits a bounded interval for
graceful exit, then kills and reaps if necessary before joining stream tasks. Failures
are aggregated in deterministic order with bounded redacted diagnostic tails. Dropping
the final application lease starts non-blocking cleanup, while the connection's
idempotent abort operation remains the no-runtime backstop.

## Stable boundary and verification

`lib.rs` is the intentional public namespace. Provisioners, cache state, process
guards, credentials, Reqwest values, propagators, compatibility probes, clocks, and
fixture controls are private. Public errors expose safe semantic coordinates and typed
inspection methods; ordinary `Display` and `Debug` do not interpolate URLs, paths,
tokens, response bodies, command output, or opaque callback text. Four errors carry the
engine's own message, and give it in both, so that a `main` that returns one prints the
reason: `QueryError::GraphQl`, `ExecError`, `SocketError::Status`, and
`SessionRefusedError`, which an engine that cannot load a session's workspace gives when a
client connects.

The stable surface is fenced by a normalized API manifest, compile-pass and
compile-fail fixtures, denied rustdoc warnings, source-policy tests, deterministic
properties, portable process/HTTP/archive/cache fixtures, and an isolated exact-target
default-connector run.

## Built-in engine boundary

The built-in Rust SDK is packaged as an acyclic OCI payload: the private operation
binary and its canonical descriptor are built before the engine embeds their content
digests. The Go layer under `core/sdk` is therefore an ABI adapter only. It translates
engine calls into closed Rust operations and applies validated changesets; Cargo,
schema interpretation, generated ownership, diagnostics, runtime provenance, and
security policy remain Rust-owned.

Operation manifests—not filenames or Go symbol names—record generated files, and
generation treats them as Dagger's Go generator treats the files it records: a recorded
file is replaced or removed only while it has its recorded digest, an unrecorded one is
replaced only when it begins with `// @generated`, and any other content is preserved.
Runtime provenance is
two-phase so pre-build input validation cannot fabricate the post-strip binary digest,
and the final container is rebuilt from a clean digest-pinned base without Cargo
caches, source, credentials, or builder state.

The private entrypoint proves registration and invocation hooks against the nested
engine session. Those hooks cannot stand in for arbitrary module dispatch or complete
module-client content, which remain separately scoped work. See
[engine-integration.md](engine-integration.md) for the reproducible build audit and the
stock-engine acceptance.

## Implementation closure and stock-engine verification

Local development is Rust-first and engine-free. Normal Cargo checks, direct Rust-owned
Go ABI tests, generated drift/ownership checks, package policy, security, and
clean-output inspection run without an engine.

Release readiness then installs the runtime from a pushed commit on a stock engine of
the target release and drives module and client flows against it, and against that
release's engine reporting a later release. The maintainer
procedure is documented in
[engine-integration.md](engine-integration.md#stock-engine-acceptance).
