"""Regression tests for real stalls, normal failures and package coverage."""
import contextlib
import io
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import engine_tests
from test_engine_warning import LOG
import workspace_tests as runner

WAIT = """\
import time
print('running 2 tests', flush=True)
print('test first ... ok', flush=True)
print('test crash::report ... ', end='', flush=True)
time.sleep(30)
"""


class Supervision(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.summary = self.root / "summary.md"
        self.output = io.StringIO()
        self.enterContext(contextlib.redirect_stdout(self.output))
        self.enterContext(patch.dict(os.environ, {"GITHUB_STEP_SUMMARY": str(self.summary)}))

    def simulate(self, source, idle=0.5):
        return runner.run_tests([sys.executable, "-I", "-c", source], "fixture", idle)

    def test_silent_then_successful(self):
        marker = self.root / "first"
        source = f"""from pathlib import Path
flag = Path({str(marker)!r})
if flag.exists():
    print('running 1 test\\ntest recovered ... ok')
    raise SystemExit(0)
flag.touch()
""" + WAIT
        code, lines = self.simulate(source)
        self.assertEqual(code, 0)
        self.assertEqual(lines, ["running 1 test", "test recovered ... ok"])
        report = self.summary.read_text(encoding="utf-8")
        self.assertIn("1/2 results, running crash::report", report)
        self.assertIn("Retrying once", report)
        self.assertEqual(self.output.getvalue().count("Running fixture"), 2)

    def test_repeated_stall_is_blocking(self):
        self.assertEqual(self.simulate(WAIT), (124, []))
        self.assertEqual(self.output.getvalue().count("Running fixture"), 2)
        self.assertIn("::error", self.output.getvalue())

    def test_reported_failure_before_stall_is_blocking(self):
        source = "print('test other ... FAILED', flush=True)\n" + WAIT
        self.assertEqual(self.simulate(source), (124, []))
        self.assertNotIn("attempt 2", self.output.getvalue())

    def test_regular_failure_is_never_retried(self):
        code, _ = self.simulate("print('error: build failed'); raise SystemExit(101)")
        self.assertEqual(code, 101)
        self.assertNotIn("attempt 2", self.output.getvalue())
        self.assertFalse(self.summary.exists())

    def test_slow_build_is_not_a_stall(self):
        code, _ = self.simulate("import time; time.sleep(0.5); print('running 0 tests')", 0.1)
        self.assertEqual(code, 0)
        self.assertFalse(self.summary.exists())

    def test_exit_124_is_not_an_idle_timeout(self):
        self.assertEqual(self.simulate("raise SystemExit(124)"), (124, []))
        self.assertFalse(self.summary.exists())

    def test_parallel_suite_retries_in_series_and_keeps_real_error(self):
        cmd = runner.CARGO + ["--workspace"]
        with patch.object(runner, "attempt", side_effect=[(None, "running 2 tests\n"),
                                                          (101, "error: build failed")]) as run:
            self.assertEqual(runner.run_tests(cmd, "fixture"), (101, ["error: build failed"]))
            self.assertEqual(run.call_args_list[1].args[0], cmd + ["--", "--test-threads=1"])

    def test_partial_catalog_failure_never_retries(self):
        with patch.object(runner, "attempt", return_value=(None, "\n".join(LOG[:-2]))) as run:
            self.assertEqual(runner.run_tests(runner.CARGO, "fixture"), (124, []))
            self.assertEqual(run.call_count, 1)

    def test_loader_and_gpu_run_serially_and_both_suites_are_required(self):
        with patch.object(engine_tests, "run_tests", side_effect=[(0, []), (0, [])]) as run:
            self.assertEqual(engine_tests.main(), 0)
            first, second = [call.args[0] for call in run.call_args_list]
            self.assertEqual(first, runner.CARGO + ["-p", "suspect-loader", "-p", "suspect-gpu", "--", "--test-threads=1"])
            self.assertEqual(second, runner.CARGO + ["--workspace", "--exclude", "suspect-loader", "--exclude", "suspect-gpu"])
            self.assertIn("--locked", runner.CARGO)
            self.assertIn("--no-fail-fast", runner.CARGO)
        for results, expected in (([(124, []), (101, LOG)], 124),
                                  ([(101, LOG), (0, [])], 101),
                                  ([(0, []), (124, LOG)], 124),
                                  ([(0, []), (101, LOG)], 101),
                                  ([(0, []), (101, LOG[:-1])], 101)):
            with patch.object(engine_tests, "run_tests", side_effect=results) as run:
                self.assertEqual(engine_tests.main(), expected)
                self.assertEqual(run.call_count, 2)


if __name__ == "__main__":
    unittest.main()
