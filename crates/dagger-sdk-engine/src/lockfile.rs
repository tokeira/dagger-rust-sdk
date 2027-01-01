//! A module's Cargo lockfile, kept in step with its Cargo manifests.
//!
//! The runtime builds a module with `--locked`, so a dependency that its author adds to
//! `Cargo.toml` must be in `Cargo.lock` as well. Cargo writes it there whenever it runs in
//! the author's checkout, but `dagger generate` may run first, or on a machine without
//! Cargo. Generation therefore does what Cargo would: it adds what the manifests now ask
//! for, drops what they no longer do, and keeps every other version as it is locked.
//! Dagger's Go SDK does the same for `go.mod` and `go.sum` with `go mod tidy`.
//!
//! The module's source digest covers the lockfile, so this runs before the generation that
//! records the digest.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::diagnostic::{EngineDiagnostic, EngineDiagnosticCode};
use crate::post_work::{Cancellation, current_allowlisted_environment};
use crate::project::absent_path_dependency;
use crate::{
    ExecutionResult, ExecutionResultKind, FormatVersion, OperationPostWork, OperationRoot,
    PackagedPostWork, PostWorkPlan, RelativeOperationPath,
};

/// Complete input to updating one module's lockfile.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LockfileRequest {
    /// Wire-format revision.
    pub format_version: FormatVersion,
    /// The module's directory beneath the operation root.
    pub module_root: RelativeOperationPath,
}

/// Updates the lockfile of the module's Cargo project, and names it if it changed.
///
/// A module without a Cargo manifest is left alone: the generation that follows reports
/// what it lacks.
pub async fn execute_lockfile(
    root: &OperationRoot,
    request: &LockfileRequest,
    cancel: &Cancellation,
) -> Result<ExecutionResult, EngineDiagnostic> {
    execute_lockfile_with_post_work(root, request, cancel, &PackagedPostWork).await
}

/// Updates the lockfile with an explicit typed post-work boundary.
pub async fn execute_lockfile_with_post_work<P: OperationPostWork>(
    root: &OperationRoot,
    request: &LockfileRequest,
    cancel: &Cancellation,
    post_work: &P,
) -> Result<ExecutionResult, EngineDiagnostic> {
    let manifest_path = beneath(request.module_root.as_str(), "Cargo.toml")?;
    let mut touched_paths = BTreeSet::new();
    if root.exists(&manifest_path) {
        let before = lockfiles(root, &request.module_root)?;
        let outcome = post_work
            .execute(
                root,
                &PostWorkPlan::UpdateLockfile {
                    manifest_path: manifest_path.clone(),
                },
                &current_allowlisted_environment(),
                cancel,
            )
            .await?;
        if !outcome.success {
            if let Some(absent) = absent_path_dependency(root, &manifest_path) {
                return Err(absent);
            }
            return Err(EngineDiagnostic::new(
                EngineDiagnosticCode::DependencyResolutionFailed,
                Some(manifest_path.as_str()),
                format!(
                    "Cargo could not update Cargo.lock for the module{}",
                    cargo_reason(&outcome.stderr)
                ),
            ));
        }
        touched_paths = lockfiles(root, &request.module_root)?
            .into_iter()
            .filter(|(path, bytes)| before.get(path) != Some(bytes))
            .map(|(path, _)| path)
            .collect();
    }
    Ok(ExecutionResult {
        format_version: FormatVersion,
        kind: ExecutionResultKind::Lockfile,
        output_root: request.module_root.clone(),
        touched_paths,
        removed_paths: BTreeSet::new(),
        operation_manifest: None,
        vcs_generated: BTreeSet::new(),
        vcs_ignored: BTreeSet::new(),
    })
}

/// Every lockfile that could be the module's: a Cargo workspace keeps one at its root,
/// which is the module's directory or one above it.
fn lockfiles(
    root: &OperationRoot,
    module_root: &RelativeOperationPath,
) -> Result<BTreeMap<RelativeOperationPath, Vec<u8>>, EngineDiagnostic> {
    let mut found = BTreeMap::new();
    let mut directory = Some(module_root.as_str());
    while let Some(current) = directory {
        let path = beneath(current, "Cargo.lock")?;
        if root.exists(&path) {
            let bytes = root.read(&path)?;
            found.insert(path, bytes);
        }
        directory = current.rsplit_once('/').map(|(parent, _)| parent);
    }
    Ok(found)
}

/// Cargo's own account of a failure: the line that states the error, without the lines
/// around it, which name paths of the build container.
fn cargo_reason(stderr: &[u8]) -> String {
    String::from_utf8_lossy(stderr)
        .lines()
        .find_map(|line| line.strip_prefix("error: "))
        .map(|reason| format!(": {reason}"))
        .unwrap_or_default()
}

fn beneath(directory: &str, name: &str) -> Result<RelativeOperationPath, EngineDiagnostic> {
    RelativeOperationPath::parse(&format!("{directory}/{name}")).map_err(|_| {
        EngineDiagnostic::new(
            EngineDiagnosticCode::OutputPathEscape,
            Some(directory),
            "lockfile path is not canonical",
        )
    })
}
