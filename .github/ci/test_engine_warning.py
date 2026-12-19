"""Regression cases for the narrow catalog warning in Windows CI."""
from engine_tests import DETAILS, TEST, known_failure
import unittest

LOG = [
    f"test {TEST} ... FAILED",
    f"thread '{TEST}' (123) panicked at crates/bogdy-hle/src/settings/menu.rs:1758:13:",
    *DETAILS,
    "test result: FAILED. 563 passed; 1 failed; 6 ignored; 0 measured; 0 filtered out; finished in 8.04s",
    "error: test failed, to rerun pass `-p bogdy-hle --lib`",
    "error: 1 target failed:",
    "    `-p bogdy-hle --lib`",
]


class CatalogWarning(unittest.TestCase):
    def test_exact_failure(self):
        self.assertTrue(known_failure(101, LOG))

    def test_other_exit_codes(self):
        for code in (0, 1, 2, -1):
            self.assertFalse(known_failure(code, LOG))

    def test_new_failures_or_incomplete_log(self):
        for extra in ("test other ... FAILED", "error: compilation failed",
                      "thread 'other' panicked at example.rs:1:1:", LOG[5]):
            self.assertFalse(known_failure(101, [extra, *LOG]))
        self.assertFalse(known_failure(101, LOG[:-1]))

    def test_changed_assertion_or_target(self):
        for i in range(len(LOG)):
            other = LOG.copy()
            other[i] = "unexpected"
            self.assertFalse(known_failure(101, other), i)
        for before, after in (("ray_tracing", "shadows"), ("Lite:", "Low:"),
                              ("1 failed;", "2 failed;"), ("bogdy-hle", "other")):
            self.assertFalse(known_failure(101, [s.replace(before, after) for s in LOG]))


if __name__ == "__main__":
    unittest.main()
