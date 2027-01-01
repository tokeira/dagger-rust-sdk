package metadata

import (
	"testing"

	"github.com/stretchr/testify/require"
)

func TestWrittenLockfile(t *testing.T) {
	const module = "workspace/ci/module"
	result := func(paths ...string) ExecutionResult {
		return ExecutionResult{FormatVersion: 1, Kind: "lockfile", OutputRoot: module, TouchedPaths: paths}
	}

	for _, lockfile := range []string{
		"workspace/ci/module/Cargo.lock",
		"workspace/ci/Cargo.lock",
		"workspace/Cargo.lock",
	} {
		written, changed, err := WrittenLockfile(result(lockfile), module)
		require.NoError(t, err)
		require.True(t, changed)
		require.Equal(t, lockfile, written)
	}

	_, changed, err := WrittenLockfile(result(), module)
	require.NoError(t, err)
	require.False(t, changed)

	for name, refused := range map[string]ExecutionResult{
		"another file":           result("workspace/ci/module/Cargo.toml"),
		"a directory beside it":  result("workspace/ci/mod/Cargo.lock"),
		"a directory beneath it": result("workspace/ci/module/vendor/Cargo.lock"),
		"two lockfiles":          result("workspace/Cargo.lock", "workspace/ci/Cargo.lock"),
		"another operation":      {FormatVersion: 1, Kind: "generation", OutputRoot: module},
		"another module":         {FormatVersion: 1, Kind: "lockfile", OutputRoot: "workspace/other"},
	} {
		_, _, err := WrittenLockfile(refused, module)
		require.Error(t, err, name)
	}
}
