// This checks compiler behavior after secret resolution. The Woodpecker 3.15 REST
// Secret API rejects a digest filter, which the repo-specific extension supplies.
package clonefixture

import (
	"fmt"
	"os"
	"strings"
	"testing"

	"go.woodpecker-ci.org/woodpecker/v3/pipeline/frontend/metadata"
	"go.woodpecker-ci.org/woodpecker/v3/pipeline/frontend/yaml"
	"go.woodpecker-ci.org/woodpecker/v3/pipeline/frontend/yaml/compiler"
)

func TestCloneSecretRestriction(t *testing.T) {
	ref := os.Getenv("NOUMENA_CLONE_FIXTURE_REF")
	if ref == "" {
		ref = "registry.example/noumena/clone:fixture@sha256:" + strings.Repeat("a", 64)
	}
	tag, digest, ok := strings.Cut(ref, "@sha256:")
	if !ok || len(digest) != 64 {
		t.Fatal("fixture ref must be digest-pinned")
	}
	otherDigest := strings.Repeat("0", 64)
	if digest == otherDigest {
		otherDigest = strings.Repeat("1", 64)
	}
	allowed := []metadata.Event{metadata.EventPush, metadata.EventPull, metadata.EventManual,
		metadata.EventCron, metadata.EventTag}
	verify := func(t *testing.T, image, extra string, event metadata.Event, wantError string) string {
		workflow, err := yaml.ParseString(fmt.Sprintf(`clone:
  - name: clone
    image: %s
    settings:
      clone_token: {from_secret: gitea_clone_token}
%s
steps:
  - name: downstream
    image: busybox
    commands: ['true']
`, image, extra))
		if err != nil {
			t.Fatal(err)
		}
		const fresh = "fixture-only-clone-token"
		const misplaced = "separately-mapped-fixture-token"
		c := compiler.New(
			compiler.WithMetadata(metadata.Metadata{Curr: metadata.Pipeline{Event: event}}),
			compiler.WithNetrc("expired-oauth-user", "expired-fixture-oauth", "git.obaven.org"),
			compiler.WithSecret(compiler.Secret{
				Name: "gitea_clone_token", Value: fresh,
				AllowedPlugins: []string{ref}, Events: allowed,
			}, compiler.Secret{
				Name: "other_allowed_secret", Value: misplaced,
				AllowedPlugins: []string{ref}, Events: allowed,
			}),
		)
		config, err := c.Compile(workflow)
		if wantError != "" {
			if err == nil || !strings.Contains(err.Error(), wantError) {
				t.Fatalf("wanted compiler rejection containing %q, got %v", wantError, err)
			}
			return ""
		}
		if err != nil {
			t.Fatal(err)
		}
		clone := config.Stages[0].Steps[0]
		if clone.Image != ref || clone.Privileged || len(clone.Commands) != 0 || len(clone.Entrypoint) != 0 {
			t.Fatal("clone step lost its immutable, unprivileged plugin configuration")
		}
		if clone.Environment["PLUGIN_CLONE_TOKEN"] != fresh || clone.Environment["CI_NETRC_PASSWORD"] != "" {
			t.Fatal("adapter must receive only the explicitly scoped credential")
		}
		downstream := config.Stages[1].Steps[0]
		if downstream.Environment["PLUGIN_CLONE_TOKEN"] != "" ||
			downstream.Environment["CI_NETRC_PASSWORD"] != "" {
			t.Fatal("checkout credentials leaked to a downstream step")
		}
		return clone.Environment["PLUGIN_BRANCH"]
	}
	for _, event := range allowed {
		t.Run(string(event), func(t *testing.T) { verify(t, ref, "", event, "") })
	}
	t.Run("other image", func(t *testing.T) {
		verify(t, "busybox", "", metadata.EventPush, "not allowed to be used with image")
	})
	t.Run("mutable tag", func(t *testing.T) {
		verify(t, tag, "", metadata.EventPush, "not allowed to be used with image")
	})
	t.Run("different digest", func(t *testing.T) {
		verify(t, tag+"@sha256:"+otherDigest, "", metadata.EventPush, "not allowed to be used with image")
	})
	for _, override := range []string{"commands: ['true']", "entrypoint: [sh]", "environment: {DEBUG: true}"} {
		t.Run(override, func(t *testing.T) {
			verify(t, ref, "    "+override, metadata.EventPush, "only allowed to be used by plugins")
		})
	}
	// The compiler's image filter alone cannot bind a secret to its intended setting.
	t.Run("compiler accepts a mistaken setting mapping", func(t *testing.T) {
		got := verify(t, ref, "      branch: {from_secret: other_allowed_secret}", metadata.EventPush, "")
		if got != "separately-mapped-fixture-token" {
			t.Fatal("expected the compiler to pass the setting that the entrypoint must reject")
		}
	})

	t.Run("other event", func(t *testing.T) {
		verify(t, ref, "", metadata.EventDeploy, "not allowed to be used with pipeline event")
	})
}
