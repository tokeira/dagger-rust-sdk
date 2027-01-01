package metadata

import (
	"fmt"
	"strings"
)

const lockfileName = "Cargo.lock"

// WrittenLockfile returns the operation path of the Cargo lockfile that a lockfile
// result changed, and false when it left the lockfile as it was. The result may name
// one lockfile and nothing else: the module's own, or that of a directory above it,
// where a Cargo workspace keeps the one its members share.
func WrittenLockfile(result ExecutionResult, moduleRoot string) (string, bool, error) {
	if result.Kind != "lockfile" || result.OutputRoot != moduleRoot ||
		result.OperationManifest != nil || len(result.VCSGenerated) != 0 || len(result.VCSIgnored) != 0 {
		return "", false, fmt.Errorf("lockfile result differs from the requested operation")
	}
	switch len(result.TouchedPaths) {
	case 0:
		return "", false, nil
	case 1:
		directory, ok := strings.CutSuffix(result.TouchedPaths[0], "/"+lockfileName)
		if ok && strings.HasPrefix(moduleRoot+"/", directory+"/") {
			return result.TouchedPaths[0], true, nil
		}
	}
	return "", false, fmt.Errorf("lockfile result names a path other than the module's Cargo.lock")
}
