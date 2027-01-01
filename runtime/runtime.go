package main

import (
	"context"
	"fmt"
	"path"
	"slices"
	"strconv"
	"strings"

	"rust-sdk/internal/dagger"
	"rust-sdk/internal/metadata"
)

// runtimeBuildScript runs the two verified Cargo vectors, the one that cleans before the
// one that builds, and promotes the binary. All of it is one exec, which holds the lock of
// the target volume, so no other build of the module can put its output there in between.
// Every path and Cargo argument arrives as a positional parameter, so the shell never
// interprets caller-derived text.
//
// Cargo cleans only a directory that is marked as a cache, and marks one only when it
// creates it, which it never does for a mounted volume.
const runtimeBuildScript = `set -eu
compiled=$1
promoted=$2
target=$3
cleaning=$4
shift 4
printf 'Signature: 8a477f597d28d172789f06886806bc55\n' > "$target/CACHEDIR.TAG"
"${@:1:cleaning}"
"${@:cleaning + 1}"
install -D -m 0755 "$compiled" "$promoted"`

const cargoPath = "/usr/local/cargo/bin/cargo"

// ModuleRuntime verifies committed generation for current modules and regenerates
// only inside a private snapshot for legacy modules before compiling the fixed target.
func (sdk *RustSDK) ModuleRuntime(
	ctx context.Context,
	modSource *dagger.ModuleSource,
	// +optional
	introspectionJSON *dagger.File,
) (*dagger.Container, error) {
	sdk, resolveErr := sdk.resolved(ctx, moduleRuntimeSource(modSource))
	if resolveErr != nil {
		return nil, resolveErr
	}
	mode := "checked-generated"
	configFormat := "current"
	if introspectionJSON != nil {
		mode = "legacy-runtime-codegen"
		configFormat = "legacy"
	}
	identity, err := moduleIdentity(ctx, modSource, configFormat)
	if err != nil {
		return nil, err
	}

	project := dag.Directory().WithDirectory(operationWorkspaceRoot, modSource.ContextDirectory())
	if introspectionJSON != nil {
		request, _, err := sdk.generationRequest(ctx, "generate-module", identity, introspectionJSON, identity.SourceSubpath)
		if err != nil {
			return nil, err
		}
		execution, err := sdk.executeOperation(ctx, request, introspectionJSON, nil, modSource.ContextDirectory(), "generation")
		if err != nil {
			return nil, fmt.Errorf("generate private legacy Rust runtime source: %w", err)
		}
		project = execution.project
	}

	descriptor, err := sdk.descriptorMetadata(ctx)
	if err != nil {
		return nil, err
	}
	policy, err := sdk.runtimePolicyMetadata(ctx)
	if err != nil {
		return nil, err
	}
	rustTarget, err := runtimeTarget(ctx, policy)
	if err != nil {
		return nil, err
	}
	runtimeRequest := map[string]any{
		"format_version": 1,
		"target":         targetIdentity(descriptor),
		"module": map[string]any{
			"name":           identity.Name,
			"original_name":  identity.OriginalName,
			"source_subpath": identity.SourceSubpath,
			"config_format":  identity.ConfigFormat,
			"source_digest":  identity.SourceDigest,
		},
		"mode":               mode,
		"operation_manifest": path.Join(identity.SourceSubpath, ".dagger/rust/operation-manifest.json"),
		"base_image_digest":  policy.RuntimeBaseDigest,
		"rust_target":        rustTarget,
	}
	requestBytes, err := metadata.CanonicalJSON(runtimeRequest)
	if err != nil {
		return nil, fmt.Errorf("encode Rust runtime request: %w", err)
	}

	cacheKey := buildCacheKey(policy.BuildImage, rustTarget, identity)
	// Cargo's package-cache lock lives in each container's own CARGO_HOME, outside these
	// shared volumes, so concurrent builds of one module would unpack crates into the same
	// registry at once; locked sharing serializes them.
	lockedCache := dagger.ContainerWithMountedCacheOpts{Sharing: dagger.CacheSharingModeLocked}
	builder := dag.Container().From(policy.BuildImage).
		// Verification resolves the locked graph, for which Cargo downloads every crate.
		WithMountedCache("/usr/local/cargo/registry", dag.CacheVolume("rust-registry-"+cacheKey), lockedCache).
		WithMountedCache("/usr/local/cargo/git", dag.CacheVolume("rust-git-"+cacheKey), lockedCache).
		WithFile(operationToolPath, sdk.engineTool(), dagger.ContainerWithFileOpts{Permissions: 0o755}).
		WithFile(operationDescriptorPath, sdk.engineDescriptor()).
		WithFile(runtimePolicyMountPath, sdk.SDKSourceDir.File(runtimePolicyPath)).
		WithDirectory(operationProjectPath, project).
		WithNewFile(operationRequestPath, string(requestBytes)).
		WithExec([]string{
			operationToolPath, "verify-runtime",
			"--request", operationRequestPath,
			"--descriptor", operationDescriptorPath,
			"--policy", runtimePolicyMountPath,
			"--project", operationProjectPath,
			"--output", runtimePlanPath,
		}, dagger.ContainerWithExecOpts{
			Expect:         dagger.ReturnTypeAny,
			RedirectStderr: runtimeDiagnosticPath,
		})
	// Querying the exit code preserves the failed container so its bounded Rust
	// diagnostic remains readable. Sync would collapse that typed failure into an
	// opaque execution error before the adapter can validate and project it.
	verified := builder
	verificationExit, err := verified.ExitCode(ctx)
	if err != nil {
		return nil, safeRuntimeFailure("verification", err)
	}
	if verificationExit != 0 {
		contents, readErr := verified.File(runtimeDiagnosticPath).Contents(ctx)
		if readErr != nil {
			return nil, safeRuntimeFailure("verification", readErr)
		}
		return nil, safeRuntimeDiagnostic("verification", []byte(contents))
	}
	planBytes, err := verified.File(runtimePlanPath).Contents(ctx)
	if err != nil {
		return nil, fmt.Errorf("read verified Rust runtime plan: %w", err)
	}
	plan, err := metadata.DecodeRuntimeBuildPlan([]byte(planBytes))
	if err != nil {
		return nil, err
	}

	// Cross-target Cargo output includes the target triple, and it lands in the target
	// cache volume, which Dagger never reads files back out of. The exec that builds
	// therefore promotes that exact file to the fixed path outside every mount, so
	// finalization reads only container state and rejects every alternate binary.
	compiledPath := path.Join(policy.CargoTargetDir, rustTarget, plan.BinaryRelativePath)
	clean := append([]string{cargoPath}, plan.CleanArgs...)
	build := append([]string{cargoPath}, plan.CargoArgs...)
	builder = verified.
		WithMountedCache(policy.CargoTargetDir, dag.CacheVolume("rust-target-"+cacheKey), lockedCache).
		WithWorkdir(operationProjectPath).
		WithExec(slices.Concat([]string{
			"/bin/bash", "-c", runtimeBuildScript, "dagger-rust-runtime-build",
			compiledPath, policy.RuntimeBinaryPath, policy.CargoTargetDir, strconv.Itoa(len(clean)),
		}, clean, build))
	built, err := builder.Sync(ctx)
	if err != nil {
		return nil, safeRuntimeFailure("Cargo build", err)
	}

	built = built.
		WithExec([]string{"/usr/bin/strip", "--strip-unneeded", policy.RuntimeBinaryPath}).
		WithExec([]string{
			operationToolPath, "finalize-runtime",
			"--plan", runtimePlanPath,
			"--policy", runtimePolicyMountPath,
			"--binary", policy.RuntimeBinaryPath,
			"--output", runtimeProvenancePath,
		})
	finalized, err := built.Sync(ctx)
	if err != nil {
		return nil, safeRuntimeFailure("finalization", err)
	}

	return dag.Container().From(policy.RuntimeBaseImage).
		WithFile(policy.RuntimeInstallPath, finalized.File(policy.RuntimeBinaryPath), dagger.ContainerWithFileOpts{Permissions: 0o755}).
		WithFile(policy.ProvenanceInstallPath, finalized.File(runtimeProvenancePath)).
		WithoutDefaultArgs().
		WithEntrypoint([]string{policy.RuntimeInstallPath}).
		WithWorkdir("/scratch"), nil
}

// buildCacheKey identifies the cache volumes that the builds of one module share. It holds
// what an earlier build's output depends on apart from the module's source: the image,
// with its toolchain and system libraries, and the target. Leaving the source out is what
// lets a build start from the dependencies that the build before the last edit compiled.
//
// The module itself is part of it because a build runs code, such as a dependency's build
// script, that can write to the volumes: a module from one repository never builds from
// what another repository's module left.
func buildCacheKey(buildImage, rustTarget string, module scopedModuleIdentity) string {
	return strings.TrimPrefix(metadata.DigestBytes([]byte(strings.Join([]string{
		buildImage, rustTarget, module.Origin, module.SourceSubpath, module.OriginalName,
	}, "\x00"))), "sha256:")
}

func runtimeTarget(ctx context.Context, policy metadata.RuntimePolicy) (string, error) {
	platform, err := dag.DefaultPlatform(ctx)
	if err != nil {
		return "", fmt.Errorf("read engine platform: %w", err)
	}
	switch {
	case strings.Contains(string(platform), "amd64"):
		return policy.LinuxAMD64Target, nil
	case strings.Contains(string(platform), "arm64"):
		return policy.LinuxARM64Target, nil
	default:
		return "", fmt.Errorf("Rust runtime does not support engine platform %q", platform)
	}
}

// Runtime process errors may contain caller-authored registry URLs or compiler source
// excerpts. The stable phase is safe to return; detailed execution remains in Dagger's
// protected execution record rather than becoming an SDK diagnostic payload.
func safeRuntimeFailure(phase string, _ error) error {
	return fmt.Errorf("Rust runtime %s failed", phase)
}

func safeRuntimeDiagnostic(phase string, contents []byte) error {
	diagnostic, err := metadata.DecodeEngineDiagnostic(contents)
	if err != nil {
		return safeRuntimeFailure(phase, err)
	}
	if diagnostic.Coordinate == "" {
		return fmt.Errorf("Rust runtime %s failed [%s]: %s", phase, diagnostic.Code, diagnostic.Message)
	}
	return fmt.Errorf(
		"Rust runtime %s failed [%s at %s]: %s",
		phase, diagnostic.Code, diagnostic.Coordinate, diagnostic.Message,
	)
}
