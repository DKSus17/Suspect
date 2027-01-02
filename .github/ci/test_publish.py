"""Dry tests of the two-host release gate, with no network or credentials."""
import os
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
from unittest.mock import patch, call
import publish as p
from release_files import GH, VB, TAG, names, notes, version
from engine_tests import main as engine_tests


class ReleaseGate(unittest.TestCase):
    tag = "v1.2.0"
    commit = "a" * 40

    def test_version(self):
        for tag in ["v1.2.0", "v1.2.0-beta", "v1.2.0-rc.2"]:
            self.assertTrue(TAG.fullmatch(tag))
        for tag in ["v1.0", "v01.2.0", "v1.2.0-extra/branch", "latest", "v1.2.0\n"]:
            self.assertFalse(TAG.fullmatch(tag))
        with patch.dict(os.environ, GITHUB_EVENT_NAME="push", GITHUB_REF="refs/tags/v999.999.999"):
            with self.assertRaisesRegex(ValueError, "Tag does not match"):
                version()

    def test_no_downgrade(self):
        with self.assertRaises(ValueError):
            p.ensure_version("v1.1.1", {"tag_name": "v1.2.0"})
        p.ensure_version("v1.10.0-beta.1", {"tag_name": "v1.9.9"})

    def test_release_requires_all_tests(self):
        with patch.dict(os.environ, SUSPECT_STRICT_RELEASE="1"), \
                patch("engine_tests.run_tests", side_effect=[(0, []), (101, [])]), \
                patch("engine_tests.known_failure", return_value=True):
            self.assertEqual(engine_tests(), 101)

    def test_no_manual_publication(self):
        with patch.dict(os.environ, GITHUB_EVENT_NAME="workflow_dispatch", GITHUB_REPOSITORY="DKSus17/Suspect"):
            with self.assertRaisesRegex(ValueError, "Only a tag"):
                p.main()

    def test_beta_is_draft_and_prerelease(self):
        tag = self.tag + "-beta.1"
        with patch.object(p, "api", return_value={"draft": True, "tag_name": tag}) as api:
            p.stage(VB, tag, self.commit, None)
        data = api.call_args.args[2]
        self.assertTrue(data["prerelease"] and data["draft"])
        self.assertIn(f"{VB}/releases/download/{tag}/", data["body"])
        self.assertEqual(data["name"], "VIctory Suspect " + tag)

    def test_names_of_3_0_0_on_and_of_before(self):
        old = "VIctory-Suspect-Launcher.exe"
        for tag in ["v1.2.0", "v1.10.0-beta.1"]:
            self.assertEqual(names(tag), ("VIctory Suspect", [old], "VIctory-Suspect-" + tag, f"VIctory-Suspect-{tag}.zip", "victory-suspect.exe"))
        self.assertEqual(names("v2.4.0")[:3], ("VIctory Suspect", [old], "VIctory-Suspect-v2.4.0"))
        for tag in ["v3.0.0", "v3.1.0-rc.1", "v10.0.0"]:
            self.assertEqual(names(tag), ("Suspect", ["Suspect-Launcher.exe", old], "Suspect-" + tag, f"Suspect-Classic-{tag[1:]}.zip", "suspect-classic.exe"))
        self.assertIn(f"[Launcher]({GH}/releases/download/v1.2.0/{old}) · [Engine ZIP]({GH}/releases/download/v1.2.0/VIctory-Suspect-v1.2.0.zip)", notes("v1.2.0", GH))
        self.assertIn(f"[Launcher]({GH}/releases/download/v3.0.0/Suspect-Launcher.exe) · [Engine ZIP]({GH}/releases/download/v3.0.0/Suspect-Classic-3.0.0.zip)", notes("v3.0.0", GH))

    def test_no_overwriting_manual_release(self):
        with patch.object(p, "api", return_value={"tag_name": "v1.1.0"}), \
                patch.object(p, "find", return_value={"body": "Manual"}), patch.object(p, "sync") as sync:
            with self.assertRaises(ValueError):
                p.distribute(self.tag, self.commit, None, {})
            sync.assert_not_called()

    def test_bad_upload_blocks_both(self):
        with patch.object(p, "api", return_value={"tag_name": "v1.1.0"}), patch.object(p, "find"), \
                patch.object(p, "sync"), patch.object(p, "stage"), patch.object(p, "fill") as fill, \
                patch.object(p, "publish") as live:
            p.find.return_value = None
            fill.side_effect = [None, ValueError("wrong bytes")]
            with self.assertRaisesRegex(ValueError, "wrong bytes"):
                p.distribute(self.tag, self.commit, None, {})
            live.assert_not_called()

    def test_verified_mirror_before_github(self):
        with patch.object(p, "api", return_value={"tag_name": "v1.1.0"}), patch.object(p, "find", return_value=None), \
                patch.object(p, "sync"), patch.object(p, "stage", return_value={}), patch.object(p, "fill"), \
                patch.object(p, "publish") as live:
            live.side_effect = [RuntimeError("mirror unavailable")]
            with self.assertRaises(RuntimeError):
                p.distribute(self.tag, self.commit, None, {})
            live.assert_called_once_with(VB, {}, self.tag, {})
            live.reset_mock(side_effect=True)
            p.distribute(self.tag, self.commit, None, {})
            self.assertEqual(live.call_args_list, [call(VB, {}, self.tag, {}), call(GH, {}, self.tag, {})])

    def test_reuse_verified_files_only(self):
        row = dict(id=9, draft=True, assets=[dict(id=12, name="test", size=4)])
        with TemporaryDirectory() as work, patch.object(p, "request", return_value=b"data"), patch.object(p, "upload") as upload:
            root = Path(work)
            (root / "test").write_bytes(b"data")
            p.fill(GH, row, root, {"test": p.sha(b"data")})
            with self.assertRaisesRegex(ValueError, "Stored bytes differ"):
                p.fill(GH, row, root, {"test": p.sha(b"fail")})
            upload.assert_not_called()
