"""The packaging of a release stops while the table of the settings codes is open."""
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TABLE = Path("engine/crates/suspect-settings-core/src/share/table.rs")
OPEN = "still open at"


@unittest.skipUnless(shutil.which("pwsh"), "needs PowerShell")
class ShareTable(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(ignore_cleanup_errors=True)
        self.addCleanup(folder.cleanup)
        self.repo = Path(folder.name)
        (self.repo / "scripts").mkdir()
        for name in ("check-share-table.ps1", "package-release.ps1"):
            shutil.copy(ROOT / "scripts" / name, self.repo / "scripts")
        self.git("init", "--quiet")

    def git(self, *args):
        subprocess.run(["git", "-C", self.repo, "-c", "user.name=test", "-c", "user.email=test@example.invalid",
                        "-c", "commit.gpgsign=false", *args], check=True, capture_output=True)

    def commit(self, text):
        """A commit whose table is the real one with `text` as its FROZEN line; without a table for None."""
        if text is not None:
            line = [s for s in (ROOT / TABLE).read_text("utf-8").splitlines() if s.startswith("pub const FROZEN")]
            self.assertEqual(len(line), 1)
            path = self.repo / TABLE
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text((ROOT / TABLE).read_text("utf-8").replace(line[0], text), "utf-8", newline="\n")
        self.git("add", "--all")
        self.git("commit", "--quiet", "--allow-empty", "-m", "x")

    def run_script(self, name, *args):
        script = self.repo / "scripts" / name
        done = subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-File", script, *args], capture_output=True, text=True,
                              encoding="utf-8", errors="replace")
        return done.returncode, " ".join((done.stdout + done.stderr).replace("|", " ").split())

    def test_only_a_closed_table_passes(self):
        for text, code, said in ((None, 0, ""), ("pub const FROZEN: bool = false;", 1, OPEN),
                                 ("pub const FROZEN: bool = true;", 0, ""), ("", 1, "does not say")):
            self.commit(text)
            got = self.run_script("check-share-table.ps1")
            self.assertEqual((got[0], said in got[1]), (code, True), (text, got))
        # The commit that is asked for, not the last one.
        self.assertEqual(self.run_script("check-share-table.ps1", "-Commit", "HEAD~1")[0], 0)
        self.assertEqual(self.run_script("check-share-table.ps1", "-Commit", "HEAD~2")[0], 1)

    def test_a_release_and_a_beta_are_not_packaged_with_an_open_one(self):
        needed = [arg for name in ("Engine", "Launcher", "Guide", "Licenses") for arg in (f"-{name}", str(self.repo / "none"))]
        for text, is_open in (("pub const FROZEN: bool = false;", True), ("pub const FROZEN: bool = true;", False)):
            self.commit(text)
            for beta in ([], ["-Tester"]):
                code, said = self.run_script("package-release.ps1", *needed, "-Name", "x", *beta)
                self.assertNotEqual(code, 0)
                self.assertEqual(OPEN in said, is_open, said)
                self.assertEqual("build-info.json" in said, not is_open, said)


if __name__ == "__main__":
    unittest.main()
