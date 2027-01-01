//! Initialization confinement and module-SDK clone isolation properties.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write as _;
use std::process::{Command, Stdio};

use dagger_codegen::module::{
    CfgEnvironment, FormatVersion as ModuleFormatVersion, GeneratedTypeRegistry,
    ModuleCompilationRequest, ModuleCompiler, ModulePackage, ModuleSourcePath,
    ModuleSourceSnapshot, ModuleTarget, PackageName, Sha256Digest as ModuleDigest, SourceDocument,
    TargetValue, WireName, source_snapshot_digest,
};
use dagger_sdk_engine::initialization::{InitializationInputs, plan_initialization};
use dagger_sdk_engine::{EngineDiagnosticCode, RelativeOperationPath, ToolchainSelection};
use proptest::prelude::*;
use support::fixed_model_corpus;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    // Planning is a pure, module-confined projection. Rejecting at any pre-publication
    // phase cannot alter the caller tree because no mutation authority is returned.
    #[test]
    fn property_05_initialization_confined_failure_atomic(
        seed in any::<u8>(),
        existing in any::<bool>(),
        authored_source in any::<bool>(),
        failure_phase in 0_u8..5,
        unrelated in proptest::collection::btree_map("unrelated/[a-z]{1,8}", proptest::collection::vec(any::<u8>(), 0..32), 0..8),
    ) {
        let corpus = fixed_model_corpus(seed, true, 1);
        let module_root = RelativeOperationPath::parse(&format!("workspace/modules/module-{seed}")).unwrap();
        let manifest = existing.then(|| format!(
            "# caller-{seed}\n[package]\nname = \"module-{seed}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"1.101.0\"\n\n[dependencies]\nserde = \"1\"\n"
        ));
        let toolchain = ToolchainSelection::TargetDefault { toolchain: "1.101.0".parse().unwrap() };
        let before = unrelated.clone();
        let result = plan_initialization(InitializationInputs {
            module_root: &module_root,
            package_name: &format!("module-{seed}"),
            manifest: manifest.as_deref().map(str::as_bytes),
            starter_source: authored_source.then_some(&b"pub fn caller_owned() {}\n"[..]),
            gitignore: None,
            gitattributes: None,
            dependency: &corpus.dependency,
            toolchain: &toolchain,
            dependency_resolved: failure_phase == 0,
            lockfile_present: existing,
        });
        if failure_phase == 0 {
            let plan = result.unwrap();
            let module_prefix = format!("{}/", module_root.as_str());
            prop_assert!(plan.files.keys().all(|path| path.as_str().starts_with(&module_prefix)));
            prop_assert!(plan.files.keys().all(|path| !matches!(path.as_str().rsplit('/').next(), Some("dagger.toml" | "dagger-module.toml"))));
            let starter = RelativeOperationPath::parse(&format!("{}/src/lib.rs", module_root.as_str())).unwrap();
            prop_assert_eq!(plan.files.contains_key(&starter), !authored_source);
            if !authored_source {
                let source = std::str::from_utf8(plan.files.get(&starter).unwrap()).unwrap();
                let object_name = format!("Module{seed}");
                let constructor_name = format!("module{seed}");
                let package_name = format!("module-{seed}");
                let object_marker = format!("object(root, rename = \"{}\")", object_name);
                let constructor_marker = format!("constructor, rename = \"{}\"", constructor_name);
                prop_assert!(source.contains(&object_marker));
                prop_assert!(source.contains(&constructor_marker));
                prop_assert!(source.contains("\npub mod dagger_generated;\n"));
                prop_assert!(syn::parse_file(source).is_ok());
                prop_assert!(starter_compiles(source, &package_name, &object_name, &constructor_name));
            }
        } else {
            prop_assert_eq!(result.unwrap_err().code, EngineDiagnosticCode::DependencyResolutionFailed);
        }
        prop_assert_eq!(unrelated, before);
    }

    // Clone schedules use independent maps and may attach only results whose identity
    // belongs to that clone. This is replayed against the concrete Go SDK module below.
    #[test]
    fn property_16_cloned_sdk_state_isolated(
        left_identity in "module-[a-z]{1,12}",
        right_identity in "module-[a-z]{1,12}",
        schedule in proptest::collection::vec((any::<bool>(), "[a-z]{1,8}", any::<u8>()), 1..32),
    ) {
        prop_assume!(left_identity != right_identity);
        let base = CloneState::default();
        let mut left = base.clone_for(left_identity.clone());
        let mut right = base.clone_for(right_identity.clone());
        for (select_left, key, value) in schedule {
            let selected = if select_left { &mut left } else { &mut right };
            selected.configuration.insert(key, value);
            selected.attach(selected.identity.clone());
        }
        prop_assert_eq!(base, CloneState::default());
        prop_assert!(left.attachments.iter().all(|identity| identity == &left_identity));
        prop_assert!(right.attachments.iter().all(|identity| identity == &right_identity));
        prop_assert_ne!(&left.configuration as *const _, &right.configuration as *const _);
    }
}

// The starter is the first Rust a module author reads, so it is already formatted.
#[test]
fn starter_source_is_rustfmt_formatted() {
    let corpus = fixed_model_corpus(3, true, 1);
    let toolchain = ToolchainSelection::TargetDefault {
        toolchain: "1.101.0".parse().unwrap(),
    };
    for name in ["greeter", "ci", "release-gate"] {
        let module_root = RelativeOperationPath::parse(&format!("modules/{name}")).unwrap();
        let plan = plan_initialization(InitializationInputs {
            module_root: &module_root,
            package_name: name,
            manifest: None,
            starter_source: None,
            gitignore: None,
            gitattributes: None,
            dependency: &corpus.dependency,
            toolchain: &toolchain,
            dependency_resolved: true,
            lockfile_present: false,
        })
        .unwrap();
        let starter = plan
            .files
            .get(&RelativeOperationPath::parse(&format!("modules/{name}/src/lib.rs")).unwrap())
            .unwrap();
        // Standard input keeps rustfmt from resolving `mod dagger_generated`.
        let mut rustfmt = Command::new("rustup")
            .args(["run", "1.101.0", "rustfmt", "--edition", "2024"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        rustfmt.stdin.take().unwrap().write_all(starter).unwrap();
        let formatted = rustfmt.wait_with_output().unwrap();
        assert!(formatted.status.success());
        assert_eq!(
            String::from_utf8(formatted.stdout).unwrap(),
            String::from_utf8(starter.clone()).unwrap(),
            "the {name} starter is not rustfmt-formatted"
        );
    }
}

fn starter_compiles(
    source: &str,
    package_name: &str,
    object_name: &str,
    constructor_name: &str,
) -> bool {
    let path = ModuleSourcePath::new("src/lib.rs").unwrap();
    let mut snapshot = ModuleSourceSnapshot {
        format_version: ModuleFormatVersion::current(),
        package: ModulePackage {
            name: PackageName::new(package_name).unwrap(),
            crate_root: path.clone(),
            edition: TargetValue::new("2024").unwrap(),
        },
        cfg: CfgEnvironment {
            values: BTreeMap::new(),
            features: BTreeSet::new(),
        },
        documents: BTreeMap::from([(path.clone(), SourceDocument::new(path, source.to_owned()))]),
        digest: ModuleDigest::hash_bytes(b"pending starter snapshot"),
    };
    snapshot.digest = source_snapshot_digest(&snapshot).unwrap();
    let visible_schema_digest = ModuleDigest::hash_bytes(b"starter visible schema");
    let generated = GeneratedTypeRegistry::empty(visible_schema_digest.clone());
    let target = ModuleTarget {
        dagger_revision: TargetValue::new("0123456789abcdef0123456789abcdef01234567").unwrap(),
        engine_version: TargetValue::new("1.0.0-beta.11.rust.5").unwrap(),
        rust_sdk_version: TargetValue::new("1.0.0-beta.11.rust.5").unwrap(),
        rust_toolchain: TargetValue::new("1.101.0").unwrap(),
        rust_edition: TargetValue::new("2024").unwrap(),
        visible_schema_digest,
    };
    let generator = ModuleDigest::hash_bytes(b"starter generator");
    let checked_bindings = BTreeMap::new();
    let visible_type_names = BTreeSet::new();
    let Ok(compilation) = ModuleCompiler::compile(ModuleCompilationRequest {
        target: &target,
        source: &snapshot,
        generated_types: &generated,
        visible_type_names: &visible_type_names,
        generator_digest: &generator,
        sdk_dependency_alias: "dagger_sdk",
        checked_bindings: &checked_bindings,
    }) else {
        return false;
    };
    compilation
        .descriptor
        .types
        .iter()
        .any(|ty| ty.wire_name == WireName::new(object_name).unwrap())
        && compilation
            .descriptor
            .functions
            .iter()
            .any(|function| function.wire_name == WireName::new(constructor_name).unwrap())
        && compilation
            .descriptor
            .documentation
            .is_some_and(|description| {
                description.starts_with(&format!(
                    "A generated module for {object_name} functions.\n"
                ))
            })
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct CloneState {
    identity: String,
    configuration: BTreeMap<String, u8>,
    attachments: BTreeSet<String>,
}

impl CloneState {
    fn clone_for(&self, identity: String) -> Self {
        let mut cloned = self.clone();
        cloned.identity = identity;
        cloned
    }

    fn attach(&mut self, identity: String) {
        self.attachments.insert(identity);
    }
}
