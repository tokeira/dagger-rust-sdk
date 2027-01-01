package main

import (
	"context"
	"fmt"

	"rust-sdk/internal/dagger"
	"rust-sdk/internal/metadata"
)

// moduleScopeLockfile returns the workspace with the Cargo lockfile of the module in
// the scope in step with its Cargo manifests, as `go mod tidy` leaves go.sum when
// Dagger's Go SDK generates a module. The runtime builds with --locked, so a dependency
// that is only in Cargo.toml would fail the module.
//
// Cargo sees the files that the engine loads with the module, which are the ones the
// runtime will build: a path dependency that is missing there fails here, where its
// author can act on it.
func (sdk *RustSDK) moduleScopeLockfile(
	ctx context.Context,
	ws *dagger.Workspace,
	scope string,
) (*dagger.Workspace, error) {
	moduleRoot, err := rebasePath(scope)
	if err != nil {
		return nil, fmt.Errorf("module path: %w", err)
	}
	execution, err := sdk.executeOperation(
		ctx,
		map[string]any{
			"request_kind": "update-lockfile",
			"request": map[string]any{
				"format_version": 1,
				"module_root":    moduleRoot,
			},
		},
		nil,
		nil,
		scopeModuleSource(ws, scope).ContextDirectory(),
		"lockfile",
	)
	if err != nil {
		return nil, err
	}
	written, changed, err := metadata.WrittenLockfile(execution.result, moduleRoot)
	if err != nil || !changed {
		return ws, err
	}
	stripped, err := metadata.StripOperationRoot([]string{written}, operationWorkspaceRoot)
	if err != nil {
		return nil, err
	}
	return ws.WithFile("/"+stripped[0], execution.project.File(written)), nil
}
