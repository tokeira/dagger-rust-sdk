# Rust SDK engine integration

This document is the maintainer contract for the private Rust compiler, engine adapter,
runtime image, SDK content, and stock-engine verification. Application lifecycle
and transport ownership are described in [architecture.md](architecture.md).

## Runtime build audit

The Rust runtime follows the observable build-safety contracts shared by established
Dagger SDKs while keeping implementation policy in Rust.

| Contract | Rust decision |
| --- | --- |
| Generation modes are explicit | Missing introspection selects checked committed generation; present introspection selects private legacy generation. Neither mode silently falls through. |
| Dependency resolution is locked | Runtime verification requires `Cargo.lock`, checks with `cargo metadata --locked`, and builds with `cargo build --locked`. |
| Mutable inputs arrive late | Schema, project, and request inputs are mounted after immutable tools and policy. |
| Builds of one module share caches | Cargo registry, Git, and target caches are keyed by the build image, the target, and the module's origin, path and name, not by its source. A build first removes the local packages' earlier output, because Cargo compares file times and would otherwise keep a binary of an earlier version. |
| Build caches are not runtime state | Those caches remain on the builder. A fresh digest-pinned runtime receives only the stripped binary and runtime manifest. |
| Credentials cannot become artifacts | Control data, runtime identity, cache keys, and generated files contain no credentials. Unsafe Cargo output becomes a bounded typed diagnostic; no socket, secret, Cargo home, or cache enters the runtime. |
| Runtime shape is fixed | The image clears inherited arguments, installs one entrypoint, and uses the engine-owned work directory and platform target. |

A build runs code: the build scripts and procedural macros of the module and its
dependencies can write to the module's caches, which its later builds read. A module from a
Git source shares them only with other versions from the same repository. Modules in a local
workspace with one path and one name share them, as successive commits on a CI engine do, so
give untrusted changes an engine of their own.

`crates/dagger-sdk-engine/tests/runtime_rebuild.rs` builds versions of a module in one
target directory with the host's Cargo and runs each.
`crates/dagger-sdk-engine/tests/runtime_properties.rs` exercises the other decisions: the
generation-mode state machine, the locked build on the pinned toolchain and target,
secret-free provenance and redacted output, and a runtime that receives only its binary
and provenance. `runtime/main_test.go` checks that a module's identity leaves out only
what generation writes. If an owning build contract changes, update the tests and review
the Rust decision rather than allowing silent drift.

## Verification boundaries

Use three deliberately separate boundaries:

1. While iterating, run the narrowest Cargo package, fixture, or direct Go ABI test.
2. Before a pull request, run the canonical Cargo and Go checks without a Dagger
   engine.
3. For runtime changes and release readiness, run the
   [stock-engine acceptance](#stock-engine-acceptance). It installs the runtime from a
   pushed commit on a stock engine of the target release and drives module and client
   flows against it, and against that release's engine reporting a later release.

## Engine-free development workflow

From the repository root, run the canonical Rust commands in `AGENTS.md`. Useful focused suites
include:

```console
cargo test -p dagger-codegen --test engine_operations --test visible_schema_properties --locked
cargo test -p dagger-sdk-engine --locked
```

The runtime's Go tests are also engine-free:

```console
cd runtime
go vet ./...
go test ./internal/metadata -count=1
DAGGER_SESSION_PORT=1 DAGGER_SESSION_TOKEN=placeholder go test . -count=1
```

The runtime's generated bindings read the session when the package loads, so its root
package needs placeholder session values; the tests never connect.

Generation is not part of the continuous local loop. Refresh bindings only when their
owning module API or schema changes, inspect that scoped diff once, and return to direct
checks.

## SDK content

Installed from a Git reference, the runtime builds its SDK content from its own commit.
`runtime/dagger-module.toml` includes the repository files the content needs, so the
engine loads them with the runtime. The runtime compiles the engine tool and rustfmt from
those crates in a digest-pinned image, adds the runtime sources, `LICENSE`, and `NOTICE`,
and seals the result with `dagger-rust-engine package-content`.

The reference the runtime is installed from decides what the modules it initializes
depend on, and what a Cargo package with [module clients](client-generation.md) depends
on. This repository's tag for the release the content carries, `vX.Y.Z`, selects
that release from crates.io, and an unversioned reference resolves to the latest release
tag:

```toml
dagger-sdk = { package = "tokeira-dagger-sdk", version = "=X.Y.Z" }
```

Any other reference, such as a commit, a branch, or a fork's tag, selects the commit it
resolves to, in the repository it names:

```toml
dagger-sdk = { package = "tokeira-dagger-sdk", git = "https://github.com/tokeira/dagger-rust-sdk", rev = "<commit>" }
```

A module's `Cargo.toml` keeps the dependency it was initialized with, while the engine
resolves the module's runtime reference each time it loads the module. A branch or an
unversioned reference therefore moves the runtime under the module whenever it resolves
to a new commit, for example after `dagger lock update`, and the module must then be
regenerated, with its `Cargo.toml` dependency changed by hand to match. Install the
runtime from a tag or a commit. A runtime whose commit has
`runtime/assets/sdk-dependency.json`, such as 0.1.0's, instead builds its content from the
commit that file names, and its modules depend on that commit.

A package's module clients are generated for the runtime the workspace installs, and
generation writes that release or commit into the package's `Cargo.toml` each time, so
the package's dependency follows the runtime. A runtime installed from a local path
names neither a release nor a commit: it initializes no module and generates no client.

## Engine compatibility

The SDK's bindings, and the code generated for modules, are compiled against the target
release's API view, so the SDK accepts an engine that serves that view and is no older
than the target. Before an implicit session is used, the SDK sends
`query { version __schemaVersion }` and decides in this order:

1. A release older than the target fails with `EngineTooOld`, and a release of another
   major version with `VersionMismatch`. Build metadata takes no part in either
   comparison.
2. A stated view other than the target's fails with `ViewMismatch`. Its message says that
   a module selects its view with `engineVersion`, and that a client gets the view of the
   Dagger CLI release that opened its session.
3. Evidence the engine does not give fails with `Unverified`: a missing or malformed
   version, a missing view, or a release whose build metadata is not a clean revision of
   eight hexadecimal digits, such as one marked `dirty`. `allow_unverified_compatibility`
   waives only this kind.

An engine that rejects `__schemaVersion` is asked for `version` alone, which still
refuses a release older than the target. The revision is checked for its form, not
compared with the target's, so the SDK does not report `RevisionMismatch`.

Generation applies the same view rule to the schema it is given. A schema that states
another view fails with `TARGET_IDENTITY_INVALID`. The runtime passes the engine's release
to the generator, which uses it only for advice: on an engine older than the target, the
message says to run the module on the target release or a later one, and otherwise it
names the `engineVersion` to declare. A later engine's copy of the target's view is
compared with the SDK's reviewed Core API by its wire contract: the types, nullability,
arguments and defaults, input fields, and enum values of every coordinate the SDK binds.
Documentation, deprecations, and fields and optional arguments the SDK does not bind take
no part. A removed coordinate fails with `SCHEMA_CORE_COORDINATE_MISSING`, and a changed
one, a new enum value, a new required argument, or a new required input field with
`SCHEMA_CORE_COORDINATE_INCOMPATIBLE`. The operation manifest records the identity of the
schema the SDK consumed rather than the bytes the engine sent, so generated files stay
current on such an engine.

## Stock-engine acceptance

`dagger call ci acceptance --commit <commit>` performs every step below for a commit
pushed to this repository and checks each result, except the README module's `publish`
([ci.md](ci.md)). It runs on the engine that calls the ci module, which
`.dagger/engine.sh` starts as a stock engine of the target release; step 13 starts another
engine of that release, as a service of the first. CI runs it for each push that touches
the runtime, the crates, the target, the README, or CI, as [ci.md](ci.md) describes.

By hand, run the acceptance with the target release's stock CLI, downloaded from
`https://dl.dagger.io/dagger/releases/<version>/` and verified against that release's
`checksums.txt` (`eval "$(.dagger/engine.sh cli)"` does both), and a dedicated engine
container. Name the container so it cannot collide with the `dagger-engine-*` containers
the CLI manages, and keep its state on a volume:

```console
docker run -d --privileged --name rust-sdk-acceptance \
  -v rust-sdk-acceptance-state:/var/lib/dagger registry.dagger.io/engine:v1.0.1
export DAGGER_ENGINE=container+docker://rust-sdk-acceptance
dagger version
```

`dagger version` must report the target engine and revision. Then, with the runtime
pushed at `<commit>`, work in a new Git repository, because `Workspace.export` needs a
Git workspace:

1. `dagger install github.com/tokeira/dagger-rust-sdk/runtime@<commit>` installs the
   runtime as an SDK module.
2. `dagger module init rust --name gate` scaffolds the module, writes its
   `dagger-module.toml`, and seals the SDK content. The module's `Cargo.toml` depends on
   `<commit>`.
3. Author exports that take and return Core types: objects, enums, and scalars, with
   defaults, an agent function, a collection, an object that serves a socket, and one
   that gives out credentials. Author
   exports that call a Dang module in the workspace as well, and an object that keeps that
   module's object and enum in private state. The Dang module has a constructor with an optional argument, a
   function with a required and an optional argument, an object of its own with fields,
   an enum, an interface that the object implements and a function returns, and a
   function that takes and returns a Core object. Another of its functions takes a
   directory that the engine fills in when a call omits it, so the engine serves the
   function's argument with `@defaultPath` and `@ignorePatterns`. Loading the module
   before regeneration fails with a diagnostic that names `dagger generate`. Then
   `dagger module client add ../greeter`, run in the module's directory, makes the Dang
   module its dependency: `dagger.toml` records the client for the module's scope, the
   module's `dagger-module.toml` gains it as its one `[[dependencies]]` table, and the
   module is regenerated.
4. `dagger generate` regenerates, and the generated files bind the dependency's types.
   A second run changes nothing, and the module's `.gitattributes` stays scoped to the
   module.
5. `dagger call gate <function>` loads the module and calls each export, with and
   without the arguments that have defaults. The engine describes the module with its
   crate documentation. `dagger agent --list` lists the agent function, and composing it
   gives a conversation the module's functions as tools, with no model involved. The
   exports that call the dependency answer with what it returns: its greeting from a
   constructor with and without the optional argument, the fields of its object, the
   name its interface gives that object, its enum's members, a Core directory it
   changed, and the workspace's root as the engine fills it in, without the files the
   ignore patterns name. The dependency's object is loaded again from its ID. The
   object that keeps the dependency's object and enum in private state answers a
   second and a third call with them. A Dang module that depends on the Rust module
   calls one of its functions. The module's collection answers the engine's `keys`,
   `list`, `get` and `subset`; values derived from it, and one passed back by its ID,
   keep their base, so the engine computes their delta against it; and the collection's
   item flag selects which items `dagger check` runs a check for. A second module, whose
   main object is a collection keyed by an enum, answers the same operations. A
   call finds in its context the trace that the engine gave it. The engine
   starts the module's socket server for a container, which reaches it by port and by Unix
   socket, and for the module itself. It reads a private Git repository with a credential
   from the module's other server.
6. Plain clients built against the commit's crates run under `dagger run`. One makes
   Void calls and exports an image; another makes each kind of generated Core call and
   meets each kind of failure the client reports; the third connects to the sockets of a
   service and of processes, serves sockets to containers, and forwards a local port;
   the fourth publishes to a private registry, pulls from it, and reads a private Git
   repository with credentials that it gives out.
7. A Cargo package that is not a module gets two clients with
   `dagger module client add`, run in its directory: one of a Dang module in the
   workspace, which has a type with an acronym in its name, and one of the Dang module
   of step 3 in this repository at `<commit>`. Generation writes
   `src/dagger_clients`, with `mod.rs`, an ownership record and a directory for each
   client, adds the SDK dependency on `<commit>` to the package's `Cargo.toml`, and
   keeps the acronym as the engine serves it. `dagger.toml` records both clients for
   the package's scope. The package declares `mod dagger_clients;` and runs under
   `dagger run`: it calls the constructor of the module at `<commit>` with its optional
   argument and one of its functions, and loads the other module's object again from
   its ID. `dagger module client update` for the client at `<commit>` changes nothing.
   `dagger generate` restores a deleted generated file, byte for byte.
   `dagger module client rm` for the client in the workspace removes its files, keeps
   its emptied ownership record, and drops it from `mod.rs`. `dagger generate` then
   refuses to overwrite a generated file that was edited, and writes nothing.
8. `dagger module init rust --name existing` adopts an existing crate at
   `.dagger/modules/existing` whose source declares a root object and
   `pub mod dagger_generated;`. Its source is unchanged, its own dependencies stay, its
   `Cargo.toml` gains the SDK dependency, and the module answers calls. A crate without
   a root object is refused, and nothing is written.
9. A module whose generated files are missing fails to load with `GENERATED_MISSING`,
   and one changed since its last generation, such as by a new dependency, with
   `GENERATED_STALE`. One whose `rust-toolchain.toml` names a release older than the
   SDK's minimum fails to load with `TOOLCHAIN_UNSUPPORTED`, even after
   `dagger generate`, and one whose agent function does not return the conversation it
   extends with the engine's reason. One whose function takes an object of a module it
   depends on regenerates, and fails to load with the engine's reason: a module's own
   functions and fields may not name a dependency's types. One whose `dagger-module.toml` declares an earlier
   release as its `engineVersion` fails `dagger generate` with `TARGET_IDENTITY_INVALID`,
   and the message names the `engineVersion` to declare.
10. `dagger module init` writes nothing outside the workspace. A `--path` that climbs out
    of it is refused, and so is a module path that is a symbolic link to a directory
    outside, with `OUTPUT_SYMLINK_ESCAPE`, which leaves that directory empty. A crate that
    already holds a file where the SDK generates one, such as `src/bin/dagger-module.rs`,
    is refused with `OWNERSHIP_CONFLICT`, and one whose SDK dependency URL carries a
    credential with `SDK_DEPENDENCY_CONFLICT`, without printing the credential. None of
    these refusals writes anything.
11. A module configured by a legacy `dagger.json`, without `dagger-module.toml` or
    generated files, loads and answers `dagger -m <path> call`. The runtime generates
    its code privately, and the workspace is unchanged.
12. A plain client's query outlasts a lost reply to a TCP keepalive probe. The client
    runs under `dagger run` with insecure root capabilities and waits 45 s on an exec.
    Meanwhile it drops the session's acknowledgements to it with iptables for 20 s,
    spanning its first probe. It also fails if no probe went unanswered, because then the
    step proved nothing.
13. An engine of the target release that reports itself as `v1.0.2+1a2b3c4d`
    while it serves the target's API view, as a later release does, runs the runtime and
    a client. On it, `dagger module init` declares the target as `engineVersion`, and the
    module regenerates without changes beside the Dang module it depends on, and answers
    calls, a collection query and a check.
    A module that declares `v1.0.2` fails `dagger generate` with
    `TARGET_IDENTITY_INVALID`, and the message names the `engineVersion` to declare. A
    plain client built from the commit accepts the engine under `dagger run`.
    `dagger call ci later-engine --commit <commit>` runs this step alone. By hand, start a
    second engine container as above, with
    `-e _EXPERIMENTAL_DAGGER_VERSION=1.0.2+1a2b3c4d`: the value replaces the
    engine's whole version, so it must carry a revision.
14. A module's `Cargo.toml` gains a crate from crates.io and one elsewhere in the
    workspace, and nothing else changes. `dagger generate` fails and names the second crate
    until the module's `dagger-module.toml` includes its directory. Then it brings
    `Cargo.lock` in step, the module answers with both crates, and a second run changes
    nothing. An edit of the workspace's crate changes the answer without compiling the one
    from crates.io again.

The README's `ci` module is a fuller module check: `test` against PostgreSQL, `build`,
and `publish` to a registry that only the engine can reach
(`docker run -d --network container:rust-sdk-acceptance registry:2`, then
`--address=localhost:5000/…`). The ci module runs its `test` and `build` unchanged, from
the block marked for it, lists and composes its `reviewer` as `dagger agent` does, and runs
`review` with a recorded conversation in which the reviewer approves, so no model is
involved; check `publish` by hand. Remove the engine container, its
volume, the registry, and any exported images afterwards.

## Immutable generated dependency

Generated Cargo projects accept either an exact registry version or a credential-free
HTTPS Git repository plus an exact lowercase 40-character revision. A path, branch,
tag-only coordinate, default branch, credential-bearing URL, query, fragment, malformed
revision, or unreachable commit fails before Cargo runs.

For Git-backed development, the selected revision must already be reachable from the
repository and contain byte-identical public SDK build inputs, so push a commit before
installing the runtime from it. The current workspace identity and the generated
project's dependency identity are separate safety contracts; never substitute a mutable
ref to make resolution pass.

This immutable dependency mechanism protects generated projects. It does not publish a
crate, create a tag, or authorize a hosted release.

## Local triage and generated ownership

Start with the owning direct Cargo test and deterministic fixture. Repair generated
ownership through scoped generation; never delete caller-authored Cargo, source, VCS,
or workspace files. Generation repairs a missing or stale lockfile, and an unlocked runtime
build never does: before a module's code is generated, `cargo update --workspace` runs over
the files that the engine loads with the module, and the lockfile is the only file the
operation may change. It comes first because the module's source digest covers the lockfile.

Operation manifests, not filenames or Go symbols, own generated files. The runtime
manifest is finalized only after the stripped binary exists, so input validation cannot
fabricate its digest. Inspect the final image for the installed binary and manifest and
confirm that Cargo homes, caches, source, credentials, and builder state are absent.
