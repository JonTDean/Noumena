import os
from pathlib import Path
import tempfile
from unittest import TestCase
from unittest.mock import patch

from hosted_build import build


class HostedBuildTests(TestCase):
    def test_arm_uses_a_fresh_target_and_glibc_228(self):
        with tempfile.TemporaryDirectory() as work:
            dest = Path(work) / "dist"
            observed = []

            def run(args, *, env=None, check):
                if args[0] != "cargo":
                    return
                self.assertEqual(args, ["cargo", "zigbuild", "--release", "--locked",
                                        "--target", "aarch64-unknown-linux-gnu.2.28", "-p", "noumena_server"])
                out = Path(env["CARGO_TARGET_DIR"])
                self.assertEqual(list(out.iterdir()), [])
                observed.append(out)
                (out / "aarch64-unknown-linux-gnu" / "release").mkdir(parents=True)

            def pack(_, __, ___, binaries, output):
                self.assertEqual(binaries, observed[-1] / "aarch64-unknown-linux-gnu" / "release")
                self.assertEqual(output, dest)
                return output

            with (patch.dict(os.environ, {"GITHUB_REF_NAME": "v1.2.3"}),
                  patch("hosted_build.source", return_value="a" * 40),
                  patch("hosted_build.selected_tag_object"),
                  patch("hosted_build.subprocess.run", side_effect=run),
                  patch("hosted_build.pack", side_effect=pack)):
                build("linux-aarch64-server", dest)
                build("linux-aarch64-server", dest)
            self.assertEqual(len(set(observed)), 2)
            self.assertTrue(all(not path.exists() for path in observed))
