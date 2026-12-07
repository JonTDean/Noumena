import os
import subprocess
from unittest import TestCase
from unittest.mock import call, patch

from source import release_version, source, tag_source

SHA = "a" * 40


class SourceTests(TestCase):
    def check(self, env, *, actual=SHA, dirty=""):
        with patch.dict(os.environ, env, clear=True):
            with patch("source.git", side_effect=[dirty, actual]):
                return source()

    def test_source_must_match_the_clean_checkout(self):
        self.assertEqual(self.check({"SOURCE_SHA": SHA}), SHA)
        for env, dirty in [({}, ""), ({"SOURCE_SHA": "b" * 40}, ""), ({"SOURCE_SHA": SHA}, "?? x")]:
            with self.subTest(env=env, dirty=dirty), self.assertRaises(ValueError):
                self.check(env, dirty=dirty)

    def test_forge_source_must_match_when_present(self):
        for key in ["CI_COMMIT_SHA", "GITHUB_SHA"]:
            with self.subTest(forge=key):
                self.assertEqual(self.check({"SOURCE_SHA": SHA, key: SHA}), SHA)
                with self.assertRaisesRegex(ValueError, key):
                    self.check({"SOURCE_SHA": SHA, key: "b" * 40})

    def test_tag_is_peeled_to_commit(self):
        with patch.dict(os.environ, {"CI_COMMIT_TAG": "v1.2.3"}, clear=True):
            raw = "b" * 40
            with patch("source.git", side_effect=[raw, SHA]) as git:
                self.assertEqual(tag_source("v1.2.3", SHA), SHA)
                self.assertEqual(git.call_args_list, [
                    call("rev-parse", "--verify", "refs/tags/v1.2.3"),
                    call("rev-parse", "--verify", f"{raw}^{{commit}}"),
                ])
            with self.assertRaisesRegex(ValueError, "CI_COMMIT_TAG"):
                tag_source("v1.2.4", SHA)

    def test_missing_or_different_tag_is_rejected(self):
        missing = subprocess.CalledProcessError(1, ["git"])
        with patch.dict(os.environ, {}, clear=True):
            with patch("source.git", side_effect=missing), self.assertRaisesRegex(ValueError, "tag"):
                tag_source("v1.2.3", SHA)
            with patch("source.git", return_value="b" * 40), self.assertRaisesRegex(ValueError, "tag"):
                tag_source("v1.2.3", SHA)

    def test_woodpecker_annotated_tag_uses_exact_ref_object_and_peeled_head(self):
        tag_object = "b" * 40
        env = {
            "SOURCE_SHA": SHA, "CI_COMMIT_SHA": tag_object, "CI_COMMIT_TAG": "v1.2.3",
            "CI_PIPELINE_EVENT": "tag", "CI_COMMIT_REF": "refs/tags/v1.2.3",
        }
        with patch.dict(os.environ, env, clear=True):
            with patch("source.git", side_effect=["", SHA, tag_object, SHA]) as git:
                self.assertEqual(source(), SHA)
                self.assertEqual(git.call_args_list[-2].args,
                                 ("rev-parse", "--verify", "refs/tags/v1.2.3"))
                self.assertEqual(git.call_args_list[-1].args,
                                 ("rev-parse", "--verify", f"{tag_object}^{{commit}}"))
            for raw, peeled in [("c" * 40, SHA), (tag_object, "c" * 40)]:
                with self.subTest(raw=raw, peeled=peeled):
                    with patch("source.git", side_effect=["", SHA, raw, peeled]):
                        with self.assertRaisesRegex(ValueError, "CI_COMMIT_SHA"):
                            source()

        for change in [{"CI_PIPELINE_EVENT": "push"}, {"CI_COMMIT_REF": "refs/tags/v1.2.4"},
                       {"CI_COMMIT_TAG": "v1.2.4"}]:
            with self.subTest(change=change), self.assertRaisesRegex(ValueError, "CI_COMMIT_SHA"):
                self.check(env | change)

    def test_woodpecker_lightweight_tag_source_is_the_commit(self):
        env = {
            "SOURCE_SHA": SHA, "CI_COMMIT_SHA": SHA, "CI_COMMIT_TAG": "v1.2.3",
            "CI_PIPELINE_EVENT": "tag", "CI_COMMIT_REF": "refs/tags/v1.2.3",
        }
        self.assertEqual(self.check(env), SHA)

    def test_github_oid_still_requires_the_exact_head(self):
        env = {"SOURCE_SHA": SHA, "GITHUB_SHA": "b" * 40, "GITHUB_REF": "refs/tags/v1.2.3"}
        with self.assertRaisesRegex(ValueError, "GITHUB_SHA"):
            self.check(env)


class ReleaseVersionTests(TestCase):
    def test_full_semver_is_preserved(self):
        for version in ("1.2.3+build.7", "1.2.3-rc.1+build-7", "1.2.3+007"):
            with self.subTest(version=version):
                try:
                    actual = release_version("v" + version)
                except ValueError as error:
                    self.fail(f"valid full SemVer rejected: {error}")
                self.assertEqual(actual, version)

    def test_invalid_semver_identifiers_are_rejected(self):
        for version in ("1.2.3+", "1.2.3+build..7", "1.2.3+build_7", "1.2.3-01",
                        "1.2.3-rc.01", "1.2.3-.rc", "01.2.3", "1.2.3+one+two"):
            with self.subTest(version=version), self.assertRaises(ValueError):
                release_version("v" + version)
