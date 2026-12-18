"""Offline tests for the two-host release plan. No writes to hosting services."""
import hashlib
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

import Release as release


class ReleaseTests(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.folder = Path(temp.name)
        checks = []
        for suffix, exe in (("-Lite", "Sync-ThemeWallpaper.exe"), ("", "AutomaticDarkColor.exe")):
            path = self.folder / f"AutomaticDarkColor{suffix}-v1.0.0-windows-x64.zip"
            with ZipFile(path, "w") as archive:
                archive.writestr(exe, b"fixture")
            checks.append(hashlib.sha256(path.read_bytes()).hexdigest() + "  " + path.name)
        (self.folder / release.SUMS).write_text("\n".join(checks), encoding="ascii")
        self.items = release.packages("1.0.0", self.folder)

    def test_different_tags_stop_release(self):
        refs = "a refs/tags/v1.0.0\na refs/tags/lite-v1.0.0"
        with patch.object(release, "command", side_effect=[refs, refs.replace("a refs", "b refs")]):
            with self.assertRaises(ValueError):
                release.common_commit(self.items)

    def test_changed_archive(self):
        self.items["v1.0.0"][2][0].write_bytes(b"changed")
        with self.assertRaises(ValueError):
            release.packages("1.0.0", self.folder)

    @patch.object(release, "read", return_value=b"null")
    @patch.object(release, "gh", return_value="[]")
    @patch.object(release, "gitee_post", return_value={"id": 123})
    def test_missing_token_no_writes_then_publish_both(self, post, gh, read):
        with patch.dict(os.environ, {"GITEE_TOKEN": ""}):
            with self.assertRaises(SystemExit):
                release.publish(self.items, "commit")
        post.assert_not_called()
        self.assertEqual(gh.call_count, 1)
        with patch.dict(os.environ, {"GITEE_TOKEN": "fixture"}):
            release.publish(self.items, "commit")
        self.assertEqual(post.call_count, 6)
        self.assertEqual([c.args[2] for c in gh.call_args_list if c.args[1] == "create"],
                         ["lite-v1.0.0", "v1.0.0"])


    @patch.dict(os.environ, {"GITEE_TOKEN": "fixture-secret"})
    @patch.object(release.request, "build_opener")
    def test_gitee_upload_uses_the_expected_file_and_form(self, opener):
        path = self.items["v1.0.0"][2][0]
        release.gitee_post({}, 42, path)
        req = opener.return_value.open.call_args.args[0]
        self.assertEqual(req.full_url, release.GITEE_API + "/42/attach_files")
        self.assertIn(b'name="access_token"', req.data)
        self.assertIn(b'name="file"', req.data)
        self.assertIn(path.name.encode(), req.data)
        self.assertIn(path.read_bytes(), req.data)
        self.assertIs(opener.call_args.args[0], release.NoRedirect)

    def metadata(self, tag):
        return {"tag_name": tag, "id": 1,
                "assets": [{"name": p.name} for p in self.items[tag][2]]}

    @patch.object(release, "gitee_post")
    @patch.object(release, "gh")
    @patch.object(release, "read")
    def test_retry_conflict_and_missing_checksum(self, read, gh, post):
        def github(*args):
            if args[1] == "list":
                return json.dumps([{"tagName": t} for t in self.items])
            return json.dumps(self.metadata(args[2]))

        def fetch(url):
            if "/tags/" in url:
                return json.dumps(self.metadata(url.split("/")[-1])).encode()
            return (self.folder / url.split("/")[-1]).read_bytes()

        gh.side_effect = github
        read.side_effect = fetch
        release.publish(self.items, "commit")
        post.assert_not_called()
        self.assertTrue(all(c.args[1] in ("list", "view") for c in gh.call_args_list))
        with patch.object(release, "verify_file", side_effect=ValueError("different")):
            with self.assertRaises(ValueError):
                release.publish(self.items, "commit")
        post.assert_not_called()
        partial = self.metadata("v1.0.0")
        partial["assets"].pop()
        read.side_effect = lambda url: json.dumps(partial).encode() if url.endswith(
            "/tags/v1.0.0") else fetch(url)
        with patch.dict(os.environ, {"GITEE_TOKEN": "fixture"}):
            release.publish(self.items, "commit")
        post.assert_called_once_with({}, 1, self.folder / release.SUMS)


if __name__ == "__main__":
    unittest.main()
