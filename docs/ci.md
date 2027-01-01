# CI

This repository's CI is a Dagger module written in Rust with this SDK. The same functions
run on a laptop and in CI. CI only starts the pinned engine and calls the module, which
Buildkite does on Namespace's agents, so moving to another CI system would change only the
trigger.

## Layout

| Path | Contents |
| --- | --- |
| `dagger.toml` | Dagger workspace: installs the Rust SDK runtime from this repository at a pinned release and registers the `ci` module |
| `dagger.lock` | Written by Dagger while `dagger.toml` names a release tag: pins that tag to its commit |
| `.dagger/modules/ci/` | The module, a Cargo project whose generated files are committed |
| `.dagger/modules/ci/acceptance/` | The acceptance's fixtures: the modules and crates it authors, its plain clients, and the sample service that the README's module builds |
| `.dagger/modules/ci/consumer/` | The application that `package` and `published` build against a release's crates, outside this repository's workspace |
| `.dagger/engine.sh` | Downloads and verifies the pinned CLI, starts the pinned engine, and prints the environment |
| `.buildkite/pipeline.yml` | Runs `gates` for every pushed commit, which `main` requires, and `acceptance` for commits that touch the runtime, the crates, the target, the README, or CI, on Namespace's agents |

The module never sees the CI system. Its constructor takes the repository, which defaults
to the workspace root without `.git` and build output; pass
`dagger call ci --source=<dir> …` to check another tree.

## Functions

| Call | What it does |
| --- | --- |
| `gates` | Runs the engine-free acceptance of [maintaining.md](maintaining.md), section 5: `cargo fmt`, `check`, `clippy -D warnings`, `doc -D warnings`, the test suite with all and with no default features, `cargo deny check`, and the generated-output check, alongside the runtime's Go tests |
| `acceptance --commit=<commit>` | Runs the [stock-engine acceptance](engine-integration.md#stock-engine-acceptance) for a commit pushed to this repository: installs the runtime from it, drives module and client flows, checks what initialization and loading refuse, runs the README module's `test` and `build`, and runs the later-engine step |
| `gates-check`, `acceptance-check` | Run `gates`, and `acceptance` for the workspace's commit, as the checks that `dagger check` runs |
| `later-engine --commit=<commit>` | Runs the acceptance's later-engine step alone: an engine of the target release that reports a later release, while it serves the target's API view, runs a module made with the commit's runtime and a plain client built from the commit |
| `package --commit=<commit>` | Packages the crates a release publishes from a pushed commit, verifies each by building it from its archive, then builds and runs an application against the archives; returns the archives, their `SHA256SUMS`, and each crate's file list |
| `published --sums=<file>` | Proves a release on crates.io: each archive crates.io serves matches the `SHA256SUMS` that `package` returned, and an application that depends on the version alone resolves both crates from crates.io, builds, and runs |

`acceptance` checks the commit as pushed. The runtime, the crates, the target, and the
README come from GitHub at that commit; only the module and its fixtures come from the
checkout. It runs on the engine that calls it, which must be of the release the commit
targets, and starts each `dagger` command in a container as a new session of that engine.
The README module's `publish` needs a registry, so it is checked by hand.

The later-engine step needs an engine of its own. It starts the target release's engine
image as a service of the engine that calls the module, with `_EXPERIMENTAL_DAGGER_VERSION`
set so that it reports `v1.0.2+1a2b3c4d`. The step's `dagger` commands reach that
engine through `DAGGER_ENGINE` and have no access to the one that calls the module. Its
state stays in the module's `ci-later-engine-state` cache volume, within the cache of the
engine that calls the module, so its own build cache outlives the step; it keeps 5 GB of
it and collects above 15 GB.

`package` and `published` bracket a release, and no CI system runs them: a maintainer
calls them by hand around publishing, as [maintaining.md](maintaining.md), section 6,
describes. `package` refuses a version crates.io already has, a warning from
`cargo package` other than its notices about tests the archives leave out, an archive over
crates.io's 10 MiB limit, and an archive that does not record the clean commit. Packaging
is reproducible, so `cargo publish` from that commit uploads the same bytes, which
`published` then checks against crates.io.

## Local use

Start the engine and put the matching CLI on `PATH`, then call the module:

```console
eval "$(.dagger/engine.sh)"
dagger call ci gates
```

The first run downloads the CLI into `~/.cache/dagger-rust-sdk/dagger/`, checks it against
its pinned SHA-256, and starts the `dagger-rust-sdk-engine-v1.0.1` container from
the image pinned by digest. Later runs reuse the container. The engine keeps its state in
the `dagger-rust-sdk-engine-v1.0.1-state` volume and collects its cache above
30 GB, because the disk it sees, such as a container VM's on a Mac, can be far larger than
the space really free.

`.dagger/engine.sh stop` stops the engine and removes its container, keeping the volume.
Stop it this way rather than with `docker rm -f`: an engine that is killed rather than
stopped discards its whole cache when it next starts.

The acceptance installs the runtime from GitHub, so push the commit first:

```console
dagger call ci acceptance --commit "$(git rev-parse HEAD)"
```

`dagger check` runs both as checks, beside the one that the module's generated files are
current, and takes the acceptance's commit from the checkout:

```console
dagger check
dagger check --check=gates-check
```

If your global Git configuration rewrites `https://github.com/` to SSH, run `dagger` with
`GIT_CONFIG_GLOBAL=/dev/null`: the engine fetches the runtime over HTTPS and cannot use
your SSH keys.

### Changing the module

Edit `.dagger/modules/ci/src/lib.rs` or its `Cargo.toml`, run `dagger generate`, and commit
the regenerated files with the change. Until you do, loading the module fails with a
diagnostic that names `dagger generate`. `Cargo.lock` is committed, because the engine
builds the module with `--locked`. The root workspace excludes `.dagger`, so Cargo
resolves the module on its own.

## The pinned SDK

The module runs on a release of this repository's own SDK, not the commit under test, so
a change cannot break the tool that checks it. `dagger.toml` and the module's
`dagger-module.toml` name the runtime at the release's tag, `dagger.lock` pins that tag to
its commit, and the module's `Cargo.toml` depends on the same release from crates.io,
which is the SDK that runtime generates modules against
([engine-integration.md](engine-integration.md#sdk-content)). To move it to another
release, `vX.Y.Z`:

1. Remove `dagger.lock`, which pins only the runtime's tag: run over an existing lock,
   `dagger module update` keeps the old tag's entries beside the new ones.
2. Run `dagger module update rust-sdk --version vX.Y.Z`, which moves `dagger.toml` and
   writes a new `dagger.lock`.
3. Set the same tag in the module's `dagger-module.toml` `[runtime] source`, by hand:
   `dagger module update` leaves it unchanged.
4. Set the module's `Cargo.toml` dependency to `version = "=X.Y.Z"`, then run
   `cargo update -p tokeira-dagger-sdk` in the module.
5. Run `dagger generate`, and commit the result.

Until a release of a new target exists, the module pins a commit of this repository
instead: the runtime at that commit, and a `git` dependency with that commit as its `rev`.
Remove `dagger.lock` first here too: a commit needs no pin, so the update writes no lock.

## Changing the Dagger release

CI proves the SDK on an engine of exactly its target release, the oldest it accepts, so a
target refresh ([maintaining.md](maintaining.md), section 3) also moves:

- `version`, the CLI checksums, and the image digest in `.dagger/engine.sh`;
- the module's SDK pin, to a commit of the new target, and `engineVersion` in
  `.dagger/modules/ci/dagger-module.toml` with it;
- `DAGGER_VERSION`, `ENGINE_IMAGE`, and the CLI checksums that the acceptance uses, and
  `LATER_VERSION` and `LATER_ENGINE_VERSION`, a release after the new target for the
  later-engine step's engine to report, in `.dagger/modules/ci/src/lib.rs`.

## Buildkite on Namespace

The [Buildkite pipeline](https://buildkite.com/tokeira/dagger-rust-sdk) has one configured
step, which uploads `.buildkite/pipeline.yml` from the commit being built. That file's steps
start the pinned engine and call the module, on Namespace's agents with 8 vCPUs and 32 GB of
memory each.

Each step keeps its engine's state on a Namespace cache volume of its own by setting
`DAGGER_RUST_SDK_ENGINE_STATE`, so the engine's build cache, Cargo's included, outlives the
job. The cache saves time but is not guaranteed: a volume's snapshots stay on the Namespace
machines that ran its jobs, so a job placed on another machine starts from that machine's
older snapshot, or from an empty volume. Namespace saves a volume only when its job passes,
and the step stops the engine before the job ends, so the saved state comes from a clean
shutdown. A volume must stay larger than the engine's 30 GB cache cap: a cache that
outgrows its volume starts empty on the next job.

Each step posts its own commit status, `buildkite/gates` or `buildkite/acceptance`, and the
pipeline's own GitHub status is off. `main` requires `buildkite/gates` from Buildkite's
GitHub app, so a branch passes it before `main` is fast-forwarded to it. `acceptance` runs
when the commit changes one of its paths: on a branch, since its merge base with `main`; on
`main`, since its first parent. A build of `main` therefore runs it again when the last
commit of a fast-forward touched those paths, and skips it when only earlier commits did.

The agents reach the host's Docker daemon, which starts the engine's privileged container,
so the agents need no privileges of their own.
