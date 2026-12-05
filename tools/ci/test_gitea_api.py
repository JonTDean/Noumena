import hashlib
import io
import os
from unittest import TestCase
from unittest.mock import patch

from gitea import Gitea, token

TAG = "v0.0.2-alpha.2"
NAME = "noumena-0.0.2-alpha.2-linux-x86_64.tar.gz"
FRIENDLY = f"/jdean/Noumena/releases/download/{TAG}/{NAME}"
ORIGIN = "https://git.obaven.org"


class GiteaApiTests(TestCase):
    def test_asset_credentials_are_never_sent_to_another_origin(self):
        api = Gitea("example-credential")
        with patch("gitea.HTTPSConnection") as connection:
            for url in ("https://evil.example/attachments/123", "http://git.obaven.org/attachments/123",
                        "https://git.obaven.org@evil.example/attachments/123"):
                with self.subTest(url=url), self.assertRaisesRegex(ValueError, "unexpected"):
                    api.asset_digest({"name": NAME, "browser_download_url": url}, 3, tag=TAG)
            connection.assert_not_called()

    def test_asset_hash_accepts_the_exact_release_download_route(self):
        api = Gitea("example-credential")
        asset = {"name": NAME, "browser_download_url": ORIGIN + FRIENDLY}
        with patch("gitea.HTTPSConnection") as connection:
            client = connection.return_value
            client.getresponse.return_value.status = 200
            client.getresponse.return_value.read.side_effect = io.BytesIO(b"abc").read
            self.assertEqual(api.asset_digest(asset, 3, tag=TAG), hashlib.sha256(b"abc").hexdigest())
            connection.assert_called_once_with("git.obaven.org", timeout=120)
            self.assertEqual(client.request.call_args.args, ("GET", FRIENDLY))

    def test_release_download_route_must_match_the_expected_origin_tag_and_asset(self):
        api = Gitea("example-credential")
        with patch("gitea.HTTPSConnection") as connection:
            for url in (
                f"http://git.obaven.org{FRIENDLY}",
                f"{ORIGIN}:443{FRIENDLY}",
                f"https://git.obaven.org@other.example{FRIENDLY}",
                ORIGIN + FRIENDLY.replace("/jdean/Noumena/", "/jdean/Other/"),
                ORIGIN + FRIENDLY.replace(f"/{TAG}/", "/v0.0.2-alpha.1/"),
                ORIGIN + FRIENDLY.replace(NAME, "SHA256SUMS"),
                ORIGIN + FRIENDLY.replace(NAME, "%6e" + NAME[1:]),
                ORIGIN + FRIENDLY + "?x=1", ORIGIN + FRIENDLY + "#z",
                ORIGIN + FRIENDLY + "?", ORIGIN + FRIENDLY + "#",
                ORIGIN + FRIENDLY + "\n",
            ):
                with self.subTest(url=url), self.assertRaisesRegex(ValueError, "unexpected"):
                    api.asset_digest({"name": NAME, "browser_download_url": url}, 3, tag=TAG)
            connection.assert_not_called()

    def test_asset_hash_requires_exact_bytes_from_the_canonical_origin(self):
        api = Gitea("example-credential")
        asset = {"name": NAME, "browser_download_url": "https://git.obaven.org/attachments/123"}
        with patch("gitea.HTTPSConnection") as connection:
            client = connection.return_value
            client.getresponse.return_value.status = 200
            client.getresponse.return_value.read.side_effect = io.BytesIO(b"abc").read
            self.assertEqual(api.asset_digest(asset, 3, tag=TAG), hashlib.sha256(b"abc").hexdigest())
            self.assertEqual(client.request.call_args.args, ("GET", "/attachments/123"))
            client.getresponse.return_value.status = 302
            with self.assertRaisesRegex(ValueError, "HTTP 302"):
                api.asset_digest(asset, 3, tag=TAG)
            self.assertEqual(client.request.call_count, 2)

    def test_malformed_token_is_never_part_of_error(self):
        with patch.dict(os.environ, {"SECRET": "test credential"}, clear=True):
            with self.assertRaisesRegex(ValueError, "^missing or invalid SECRET credential$"):
                token("SECRET")
