package main

import "testing"

func TestBuildsOfOneModuleShareTheirCaches(t *testing.T) {
	const image, target = "docker.io/library/rust@sha256:a", "aarch64-unknown-linux-gnu"
	module := scopedModuleIdentity{
		Name: "gate", OriginalName: "gate", SourceSubpath: "workspace/gate",
		SourceDigest: "sha256:a", ResolvedPin: "1e6e0d5c7ccfe1c712c692c229fe2c0b35d55a4b",
		Origin: "GIT_SOURCE\x00https://example.invalid/one",
	}
	key := buildCacheKey(image, target, module)

	edited := module
	edited.SourceDigest = "sha256:b"
	edited.ResolvedPin = "ac669653c462624f8d14a656e209b40791fba451"
	if buildCacheKey(image, target, edited) != key {
		t.Fatal("another version of the module starts from empty caches")
	}

	repository, directory, name := module, module, module
	repository.Origin = "GIT_SOURCE\x00https://example.invalid/two"
	directory.SourceSubpath = "workspace/other"
	name.OriginalName = "other"
	for difference, other := range map[string]string{
		"repository": buildCacheKey(image, target, repository),
		"directory":  buildCacheKey(image, target, directory),
		"name":       buildCacheKey(image, target, name),
		"image":      buildCacheKey("docker.io/library/rust@sha256:b", target, module),
		"target":     buildCacheKey(image, "x86_64-unknown-linux-gnu", module),
	} {
		if other == key {
			t.Errorf("a build with another %s shares the caches", difference)
		}
	}
}
