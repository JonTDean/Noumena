from unittest import TestCase

from runtime import validate

HOST = "registry.internal.obaven.org"
DIGEST = "sha256:" + "a" * 64


class RuntimeTests(TestCase):
    def setUp(self):
        self.config = {
            "NOUMENA_CI_NAMESPACE": "noumena-ci-jobs",
            "NOUMENA_REGISTRY": HOST,
            "NOUMENA_CI_IMAGE": f"{HOST}/noumena/ci:runner@{DIGEST}",
            "NOUMENA_RELEASE_IMAGE": f"{HOST}/noumena/release@{DIGEST}",
            "NOUMENA_KANIKO_IMAGE": f"ghcr.io/osscontainertools/kaniko:version-debug@{DIGEST}",
            "CARGO_BUILD_JOBS": "8",
        }

    def test_accepts_scoped_config_with_pinned_images(self):
        self.assertEqual(validate(self.config), self.config)

    def test_rejects_untrusted_config_and_missing_keys(self):
        for changes in [
            {"PATH": "/untrusted"}, {"NOUMENA_CI_NAMESPACE": "default"}, {"CARGO_BUILD_JOBS": "0"},
            {"NOUMENA_REGISTRY": "elsewhere"},
            {"NOUMENA_CI_IMAGE": f"{HOST}/noumena/ci:latest"},
            {"NOUMENA_KANIKO_IMAGE": f"other.example/kaniko@{DIGEST}"},
        ]:
            with self.subTest(changes=changes), self.assertRaises(ValueError):
                validate(self.config | changes)
        del self.config["CARGO_BUILD_JOBS"]
        with self.assertRaises(ValueError):
            validate(self.config)
