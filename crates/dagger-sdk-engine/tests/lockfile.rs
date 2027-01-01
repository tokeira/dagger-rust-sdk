//! A module's lockfile update, through the production operation with the host's Cargo.
//!
//! The packages depend on each other by path alone, so Cargo needs no registry.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use dagger_sdk_engine::post_work::{Cancellation, ProcessOutcome, command_spec};
use dagger_sdk_engine::{
    EngineDiagnostic, EngineDiagnosticCode, EngineExecutionRequest, ExecutionResult,
    ExecutionResultKind, FormatVersion, LockfileRequest, OperationPostWork, OperationRoot,
    PostWorkPlan, RelativeOperationPath, canonical_bytes, decode_canonical,
    execute_lockfile_with_post_work,
};

const MODULE: &str = "workspace/module";

/// Runs the arguments of the production command with the pinned Cargo of the host, in the
/// operation root.
struct HostCargo<'a>(&'a Path);

impl OperationPostWork for HostCargo<'_> {
    async fn execute(
        &self,
        _root: &OperationRoot,
        plan: &PostWorkPlan,
        _environment: &BTreeMap<String, String>,
        _cancel: &Cancellation,
    ) -> Result<ProcessOutcome, EngineDiagnostic> {
        assert!(matches!(plan, PostWorkPlan::UpdateLockfile { .. }));
        let output = Command::new("rustup")
            .args(["run", "1.101.0", "cargo"])
            .args(command_spec(plan).arguments)
            .env("CARGO_NET_OFFLINE", "true")
            .current_dir(self.0)
            .output()
            .unwrap();
        Ok(ProcessOutcome {
            success: output.status.success(),
            stdout: output.stdout,
            stderr: output.stderr,
            truncated: false,
        })
    }
}

fn write(root: &Path, path: &str, contents: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

fn package(root: &Path, directory: &str, name: &str, rest: &str) {
    write(
        root,
        &format!("{directory}/Cargo.toml"),
        &format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n{rest}"),
    );
    write(root, &format!("{directory}/src/lib.rs"), "");
}

async fn update(root: &Path) -> Result<ExecutionResult, EngineDiagnostic> {
    let request = EngineExecutionRequest::UpdateLockfile(LockfileRequest {
        format_version: FormatVersion,
        module_root: RelativeOperationPath::parse(MODULE).unwrap(),
    });
    // The adapter sends the request as canonical JSON.
    let EngineExecutionRequest::UpdateLockfile(request) =
        decode_canonical(&canonical_bytes(&request).unwrap()).unwrap()
    else {
        panic!("the request keeps its kind");
    };
    execute_lockfile_with_post_work(
        &OperationRoot::open(root).unwrap(),
        &request,
        &Cancellation::default(),
        &HostCargo(root),
    )
    .await
}

fn touched(path: &str) -> BTreeSet<RelativeOperationPath> {
    BTreeSet::from([RelativeOperationPath::parse(path).unwrap()])
}

#[tokio::test]
async fn a_dependency_added_to_the_manifest_reaches_the_lockfile_once() {
    let root = tempfile::tempdir().unwrap();
    package(root.path(), "workspace/libs/shared", "shared", "");
    package(root.path(), MODULE, "module", "");

    let created = update(root.path()).await.unwrap();
    assert_eq!(created.kind, ExecutionResultKind::Lockfile);
    assert_eq!(
        created.touched_paths,
        touched("workspace/module/Cargo.lock")
    );

    package(
        root.path(),
        MODULE,
        "module",
        "[dependencies]\nshared = { path = \"../libs/shared\" }\n",
    );
    let updated = update(root.path()).await.unwrap();
    assert_eq!(
        updated.touched_paths,
        touched("workspace/module/Cargo.lock")
    );
    let lockfile = fs::read_to_string(root.path().join(MODULE).join("Cargo.lock")).unwrap();
    assert!(lockfile.contains("name = \"shared\""), "{lockfile}");

    let settled = update(root.path()).await.unwrap();
    assert_eq!(settled.touched_paths, BTreeSet::new());
}

#[tokio::test]
async fn a_cargo_workspace_keeps_its_lockfile_at_its_root() {
    let root = tempfile::tempdir().unwrap();
    write(
        root.path(),
        "workspace/Cargo.toml",
        "[workspace]\nmembers = [\"module\"]\nresolver = \"3\"\n",
    );
    package(root.path(), MODULE, "module", "");

    let updated = update(root.path()).await.unwrap();

    assert_eq!(updated.touched_paths, touched("workspace/Cargo.lock"));
}

#[tokio::test]
async fn a_module_without_a_cargo_manifest_is_left_alone() {
    let root = tempfile::tempdir().unwrap();
    write(root.path(), "workspace/module/dagger.json", "{}");

    let result = update(root.path()).await.unwrap();

    assert_eq!(result.touched_paths, BTreeSet::new());
}

#[tokio::test]
async fn a_failure_gives_the_reason_that_cargo_states() {
    let root = tempfile::tempdir().unwrap();
    package(root.path(), "workspace/libs/shared", "shared", "");
    package(
        root.path(),
        MODULE,
        "module",
        "[dependencies]\nshared = { path = \"../libs/shared\", version = \"2\" }\n",
    );

    let failure = update(root.path()).await.unwrap_err();

    assert_eq!(
        failure.code,
        EngineDiagnosticCode::DependencyResolutionFailed
    );
    assert_eq!(
        failure.coordinate.as_deref(),
        Some("workspace/module/Cargo.toml")
    );
    assert!(
        failure.message.starts_with(
            "Cargo could not update Cargo.lock for the module: failed to select a version for \
             the requirement `shared"
        ),
        "{}",
        failure.message
    );
    assert!(!failure.message.contains(root.path().to_str().unwrap()));
}

// The explicit `[workspace]` changes what Cargo does with the absent package: it then
// refuses to describe the module at all.
#[tokio::test]
async fn a_path_dependency_outside_the_loaded_files_is_named() {
    for (workspace, dependency) in [
        (
            "",
            "[dependencies]\nshared = { path = \"../libs/shared\" }\n",
        ),
        (
            "[workspace]\n",
            "[target.'cfg(unix)'.build-dependencies.shared]\npath = \"../libs/shared\"\n",
        ),
        (
            "",
            "[dev-dependencies]\nshared = { path = \"../../../shared\" }\n",
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        package(root.path(), "workspace/libs/present", "present", "");
        package(
            root.path(),
            MODULE,
            "module",
            &format!(
                "{dependency}\n[dependencies.present]\npath = \"../libs/present\"\n{workspace}"
            ),
        );

        let failure = update(root.path()).await.unwrap_err();

        assert_eq!(
            failure.message,
            "the path dependency `shared` is not among the files that Dagger loads with the \
             module; if its directory is outside the module's, add it to `include` in \
             dagger-module.toml",
            "{dependency}"
        );
    }
}
