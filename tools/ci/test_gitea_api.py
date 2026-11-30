import hashlib
import io
import os
from unittest import TestCase
from unittest.mock import patch

from gitea import Gitea, token


class GiteaApiTests(TestCase):
    def test_asset_credentials_are_never_sent_to_another_origin(self):
        api = Gitea("example-credential")
        with patch("gitea.HTTPSConnection") as connection:
            for url in ("https://evil.example/attachments/123", "http://git.obaven.org/attachments/123",
                        "https://git.obaven.org@evil.example/attachments/123"):
                with self.subTest(url=url), self.assertRaisesRegex(ValueError, "unexpected"):
                    api.asset_digest({"browser_download_url": url}, 3)
            connection.assert_not_called()

    def test_asset_hash_requires_exact_bytes_from_the_canonical_origin(self):
        api = Gitea("example-credential")
        asset = {"browser_download_url": "https://git.obaven.org/attachments/123"}
        with patch("gitea.HTTPSConnection") as connection:
            client = connection.return_value
            client.getresponse.return_value.status = 200
            client.getresponse.return_value.read.side_effect = io.BytesIO(b"abc").read
            self.assertEqual(api.asset_digest(asset, 3), hashlib.sha256(b"abc").hexdigest())
            self.assertEqual(client.request.call_args.args, ("GET", "/attachments/123"))
            client.getresponse.return_value.status = 302
            with self.assertRaisesRegex(ValueError, "HTTP 302"):
                api.asset_digest(asset, 3)
            self.assertEqual(client.request.call_count, 2)

    def test_malformed_token_is_never_part_of_error(self):
        with patch.dict(os.environ, {"SECRET": "test credential"}, clear=True):
            with self.assertRaisesRegex(ValueError, "^missing or invalid SECRET credential$"):
                token("SECRET")
