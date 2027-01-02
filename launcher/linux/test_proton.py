"""Offline checks for the experimental 2.x profile. No game, SDK or Wine required."""
import hashlib
from pathlib import Path
import runpy
import tempfile
import unittest
from unittest.mock import patch
from zipfile import ZipFile

helper = runpy.run_path(str(Path(__file__).with_name("proton.py")))
profile, install = helper["profile"], helper["install_sdk"]


class Profile(unittest.TestCase):
    def test_scoped(self):
        old = {"DXVK_NVAPI_DRS_SETTINGS": "0x1234=9,0x001abc0f=0", "WINEDLLOVERRIDES": "x,d3dcompiler_47=b"}
        env = profile(old, compiler=True)
        self.assertEqual(env["DXVK_NVAPI_DRS_SETTINGS"], "0x1234=9,0x001ABC0F=0x80000000")
        self.assertEqual(env["WINEDLLOVERRIDES"], "x=b;d3dcompiler_47=n")
        self.assertEqual(old["WINEDLLOVERRIDES"], "x,d3dcompiler_47=b")
        self.assertEqual(profile(env, compiler=True), env)
        self.assertNotIn("DXVK_HDR", env)
        self.assertNotIn("SUSPECT_ALLOW_TREE_TESSELLATION", env)
        self.assertEqual(env["SUSPECT_SKIP_NV_PROFILE_PROMPT"], "1")

    def test_mod_menu(self):
        self.assertNotIn("WINEDLLOVERRIDES", profile({}))
        self.assertEqual(profile({}, menu=True)["WINEDLLOVERRIDES"], "xinput1_4=n,b")
        for own in ["XInput1_4.dll=b", "x,xinput1_4=n;y=b"]:
            self.assertEqual(profile({"WINEDLLOVERRIDES": own}, menu=True)["WINEDLLOVERRIDES"], own)
        env = profile({"WINEDLLOVERRIDES": "winhttp=n,b;"}, compiler=True, menu=True)
        self.assertEqual(env["WINEDLLOVERRIDES"], "winhttp=n,b;d3dcompiler_47=n;xinput1_4=n,b")

    def test_hdr_modes(self):
        self.assertEqual(profile({}, wayland=True)["PROTON_ENABLE_WAYLAND"], "1")
        self.assertNotIn("PROTON_ENABLE_HDR", profile({}, wayland=True))
        env = profile({}, legacy_hdr=True, trees=True)
        for key in ["PROTON_ENABLE_WAYLAND", "PROTON_ENABLE_HDR", "DXVK_HDR", "SUSPECT_ALLOW_TREE_TESSELLATION"]:
            self.assertEqual(env[key], "1")

    def test_exact_pins(self):
        self.assertEqual(len(helper["FILES"]), 12)
        self.assertEqual(sum(name.endswith(".dll") for _, name, _, _ in helper["FILES"]), 9)

    def test_install_fails_closed(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "suspect-classic.exe").touch()
            sdk = root / "sdk.zip"
            pins = [("a", "dlss/a", 1, hashlib.sha256(b"a").hexdigest()),
                    ("b", "streamline/b", 1, hashlib.sha256(b"b").hexdigest())]
            with patch.dict(install.__globals__, FILES=pins):
                for payload in [b"c", b"b"]:
                    with ZipFile(sdk, "w") as archive:
                        archive.writestr("SDK/a", b"a")
                        archive.writestr("SDK/b", payload)
                        # NVIDIA's ZIP has two license.txt of different sizes.
                        archive.writestr("SDK/external/x/b", b"longer")
                        archive.writestr("../outside", b"never extracted")
                    if payload == b"c":
                        with self.assertRaises(ValueError):
                            install(sdk, root)
                        self.assertFalse((root / "dlss").exists())
                    else:
                        install(sdk, root)
                        install(sdk, root)
                        self.assertEqual((root / "dlss/a").read_bytes(), b"a")
                        (root / "dlss/a").write_bytes(b"x")
                        with self.assertRaises(ValueError):
                            install(sdk, root)
                        self.assertEqual((root / "dlss/a").read_bytes(), b"x")

    def test_install_knows_the_engine_by_both_names(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            sdk = root / "sdk.zip"
            with ZipFile(sdk, "w") as archive:
                archive.writestr("a", b"a")
            with patch.dict(install.__globals__, FILES=[("a", "dlss/a", 1, hashlib.sha256(b"a").hexdigest())]):
                with self.assertRaisesRegex(ValueError, "suspect-classic.exe"):
                    install(sdk, root)
                self.assertFalse((root / "dlss").exists())
                # Up to 2.4.0, and from 3.0.0 on.
                for name in ["victory-suspect.exe", "suspect-classic.exe"]:
                    (root / name).touch()
                    install(sdk, root)
                    (root / name).unlink()
                self.assertEqual((root / "dlss/a").read_bytes(), b"a")

    def test_find_never_guesses(self):
        with tempfile.TemporaryDirectory() as folder:
            sdk = Path(folder) / "sdk.zip"
            with ZipFile(sdk, "w") as archive:
                archive.writestr("license.txt", b"right")
                archive.writestr("external/ngx-sdk/license.txt", b"right")
                archive.writestr("one/twin", b"same")
                archive.writestr("two/twin", b"same")
            with ZipFile(sdk) as archive:
                find = helper["find"]
                self.assertEqual(find(archive, "license.txt", 5).filename, "license.txt")
                self.assertIsNone(find(archive, "license.txt", 6))
                self.assertIsNone(find(archive, "twin", 4))
                self.assertIsNone(find(archive, "none", 4))


if __name__ == "__main__":
    unittest.main()
