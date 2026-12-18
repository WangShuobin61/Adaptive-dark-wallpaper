"""Offline tests for the privileged workflow's inputs."""
import hashlib
import io
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import Mock, patch
from zipfile import ZipFile

import ReleaseCI as ci


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.run = dict(event="push", conclusion="success",
                        head_repository={"full_name": ci.rel.GH},
                        path=".github/workflows/windows.yml",
                        head_branch="v1.2.3", head_sha="a" * 40)

    @patch.object(ci.rel, "command")
    def test_edition_selection(self, command):
        for line, only in [('version.workspace = true', False), ('version = "1.2.3"', False),
                           ('version = "1.0.0"', True)]:
            command.return_value = "[package]\n" + line
            self.assertEqual(ci.full_only("1.2.3", "HEAD"), only)

    def test_full_archive_requires_explicit_single_edition(self):
        package = io.BytesIO()
        with ZipFile(package, "w") as zip_file:
            zip_file.writestr("AutomaticDarkColor.exe", b"sample")
        name = "AutomaticDarkColor-v1.2.3-windows-x64.zip"
        checksum = hashlib.sha256(package.getvalue()).hexdigest()
        artifact = io.BytesIO()
        with ZipFile(artifact, "w") as zip_file:
            zip_file.writestr(name, package.getvalue())
            zip_file.writestr(ci.rel.SUMS, checksum + "  " + name)
        data = artifact.getvalue()
        digest = "sha256:" + hashlib.sha256(data).hexdigest()
        with tempfile.TemporaryDirectory() as temp, patch.object(ci, "DIST", Path(temp)):
            with self.assertRaisesRegex(ValueError, "contents"):
                ci.stage(data, digest, "1.2.3")
            ci.stage(data, digest, "1.2.3", True)
            self.assertEqual(list(ci.rel.packages("1.2.3", ci.DIST, True)), ["v1.2.3"])

    def test_accept_stable_tag(self):
        self.assertEqual(ci.validate_run(self.run), ("1.2.3", self.run["head_sha"]))

    def test_untrusted_or_nonrelease_runs(self):
        for field, value in [
            ("event", "pull_request"), ("path", ".github/workflows/other.yml"),
            ("conclusion", "failure"), ("head_repository", {"full_name": "other/fork"}),
            ("head_branch", "main"), ("head_branch", "lite-v1.2.3"),
            ("head_branch", "v1.2.3-rc1"), ("head_branch", "v1.2.3/extra"),
            ("head_sha", "--help"),
        ]:
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                ci.validate_run({**self.run, field: value})

    def test_unsafe_archive_or_bad_digest(self):
        output = io.BytesIO()
        with ZipFile(output, "w") as archive:
            archive.writestr("../Release.py", b"wrong")
        data = output.getvalue()
        with self.assertRaisesRegex(ValueError, "digest"):
            ci.stage(data, "sha256:bad", "1.2.3")
        with self.assertRaisesRegex(ValueError, "contents"):
            ci.stage(data, "sha256:" + hashlib.sha256(data).hexdigest(), "1.2.3")

    @patch.object(ci.rel, "publish")
    @patch.object(ci.rel, "common_commit", return_value="b" * 40)
    @patch.object(ci.rel, "packages", return_value={})
    def test_retargeted_tag(self, packages, common_commit, publish):
        with tempfile.TemporaryDirectory() as temp, patch.object(ci, "DIST", Path(temp)):
            (ci.DIST / "source.json").write_text(json.dumps(["1.2.3", "a" * 40, False]))
            with self.assertRaisesRegex(ValueError, "exact Windows build"):
                ci.publish()
        publish.assert_not_called()

    @patch.dict(os.environ, {"GITEE_TOKEN": ""})
    def test_no_token(self):
        with self.assertRaises(SystemExit):
            ci.check_auth()

    @patch.dict(os.environ, {"GITEE_TOKEN": "test-value"})
    @patch.object(ci.request, "build_opener")
    def test_access_uses_only_official_endpoint(self, build_opener):
        opener = build_opener.return_value
        response = opener.open.return_value.__enter__.return_value
        response.read = Mock(return_value=json.dumps([{"full_name": ci.rel.GE}]).encode())
        ci.check_auth()
        req = opener.open.call_args.args[0]
        self.assertTrue(req.full_url.startswith("https://gitee.com/api/v5/user/repos?"))
        self.assertNotIn("test-value", req.full_url)
        self.assertEqual(req.get_header("Authorization"), "Bearer test-value")
        response.read = Mock(return_value=b"[]")
        with self.assertRaises(SystemExit):
            ci.check_auth()


if __name__ == "__main__":
    unittest.main()
