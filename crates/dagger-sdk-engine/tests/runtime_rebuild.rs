//! A module's build in a target directory that an earlier build of it filled, with the
//! host's Cargo and the arguments that runtime verification plans.

mod support;

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

use dagger_sdk_engine::project::promote_runtime_project;
use dagger_sdk_engine::runtime::{runtime_cargo_arguments, runtime_clean_arguments};
use dagger_sdk_engine::{
    ArtifactOwnership, ArtifactRecord, CargoPackage, CargoTarget, DiscoveredCargoProject,
    OperationRoot, RelativeOperationPath, RustTarget, ToolchainSelection,
};
use sha2::{Digest as _, Sha256};
use support::fixed_model_corpus;

const MODULE: &str = "workspace/module";
const BINARY: &str = "workspace/module/src/bin/dagger-module.rs";
const MAIN: &str =
    "fn main() {\n    print!(\"{} {} {}\", env!(\"BUILT\"), shared::WORD, word::word!());\n}\n";

fn path(value: &str) -> RelativeOperationPath {
    RelativeOperationPath::parse(value).unwrap()
}

/// Writes a file with a time long before any build, as a file from the engine can have.
fn write(root: &Path, file: &str, contents: &str) {
    let file = root.join(file);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, contents).unwrap();
    File::options()
        .write(true)
        .open(&file)
        .unwrap()
        .set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(1))
        .unwrap();
}

/// A module with a build script, a path dependency and a procedural macro, each of which
/// answers with `version`.
fn project(root: &Path, version: &str) {
    write(
        root,
        "workspace/module/Cargo.toml",
        "[package]\nname = \"module\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [dependencies]\nshared = { path = \"../shared\" }\nword = { path = \"../word\" }\n",
    );
    write(root, BINARY, MAIN);
    write(
        root,
        "workspace/module/build.rs",
        &format!("fn main() {{\n    println!(\"cargo::rustc-env=BUILT={version}\");\n}}\n"),
    );
    write(
        root,
        "workspace/shared/Cargo.toml",
        "[package]\nname = \"shared\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write(
        root,
        "workspace/shared/src/lib.rs",
        &format!("pub const WORD: &str = \"{version}\";\n"),
    );
    write(
        root,
        "workspace/word/Cargo.toml",
        "[package]\nname = \"word\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [lib]\nproc-macro = true\n",
    );
    write(
        root,
        "workspace/word/src/lib.rs",
        &format!(
            "#[proc_macro]\npub fn word(_: proc_macro::TokenStream) -> proc_macro::TokenStream {{\n    \
             \"\\\"{version}\\\"\".parse().unwrap()\n}}\n"
        ),
    );
}

fn cargo(root: &Path, arguments: &[String]) -> String {
    let output = Command::new("rustup")
        .args(["run", "1.101.0", "cargo"])
        .args(arguments)
        .env("CARGO_NET_OFFLINE", "true")
        .env_remove("RUSTFLAGS")
        .current_dir(root)
        .output()
        .unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(output.status.success(), "{arguments:?}\n{stderr}");
    stderr
}

fn host() -> RustTarget {
    let version = Command::new("rustup")
        .args(["run", "1.101.0", "rustc", "-vV"])
        .output()
        .unwrap();
    String::from_utf8(version.stdout)
        .unwrap()
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .unwrap()
        .parse()
        .unwrap()
}

// Without the cleaning step Cargo takes the older file times to mean that nothing has
// changed, and the second build answers with the first version.
#[test]
fn a_kept_target_directory_never_brings_back_an_earlier_binary() {
    let temporary = tempfile::tempdir().unwrap();
    let root = temporary.path();
    let target_directory = tempfile::tempdir().unwrap();
    // The adapter marks the mounted volume as a cache, without which Cargo cleans nothing.
    fs::write(
        target_directory.path().join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n",
    )
    .unwrap();
    let target = host();
    project(root, "one");
    cargo(
        root,
        &[
            "generate-lockfile",
            "--manifest-path",
            "workspace/module/Cargo.toml",
        ]
        .map(str::to_owned),
    );

    let corpus = fixed_model_corpus(0, true, 1);
    let mut manifest = corpus.manifest.clone();
    manifest.artifacts = BTreeMap::from([(
        path(BINARY),
        ArtifactRecord {
            digest: format!("sha256:{:x}", Sha256::digest(MAIN))
                .parse()
                .unwrap(),
            ownership: ArtifactOwnership::Generator,
            ..manifest.artifacts.values().next().unwrap().clone()
        },
    )]);
    let toolchain = manifest.target.rust_toolchain.clone();
    let planned = promote_runtime_project(
        &OperationRoot::open(root).unwrap(),
        DiscoveredCargoProject {
            workspace_root: path(MODULE),
            target_package: CargoPackage {
                package_id: "module".parse().unwrap(),
                name: "module".parse().unwrap(),
                manifest_path: path("workspace/module/Cargo.toml"),
                package_root: path(MODULE),
            },
            lockfile: Some(path("workspace/module/Cargo.lock")),
            toolchain: ToolchainSelection::TargetDefault {
                toolchain: toolchain.clone(),
            },
        },
        CargoTarget {
            name: "dagger-module".parse().unwrap(),
            source_path: path(BINARY),
        },
        toolchain,
        &manifest,
    )
    .unwrap();
    assert_eq!(
        planned
            .local_packages
            .iter()
            .map(|package| package.as_str())
            .collect::<Vec<_>>(),
        ["module", "shared", "word"]
    );

    // The plan names the target directory of the build container.
    let here = |arguments: Vec<String>| {
        arguments
            .into_iter()
            .map(|argument| {
                if argument == "/var/lib/dagger/rust/target" {
                    target_directory.path().to_str().unwrap().to_owned()
                } else {
                    argument
                }
            })
            .collect::<Vec<_>>()
    };
    let clean = here(runtime_clean_arguments(&planned, &target));
    let build = here(runtime_cargo_arguments(&planned, &target));
    for version in ["one", "two", "one"] {
        project(root, version);
        cargo(root, &clean);
        cargo(root, &build);
        let answer = Command::new(
            target_directory
                .path()
                .join(target.to_string())
                .join("release/dagger-module"),
        )
        .output()
        .unwrap();
        assert_eq!(
            String::from_utf8(answer.stdout).unwrap(),
            format!("{version} {version} {version}")
        );
    }
}
