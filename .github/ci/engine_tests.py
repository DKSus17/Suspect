"""Run both 2.x engine suites strictly. The 1.x diagnostic matcher is retained for archived test logs."""
import re
import sys
from workspace_tests import CARGO, run_tests

TEST = "settings::menu::tests::the_catalogs_have_every_text_of_the_menu"
PREFIX = "Off: the title's ray-traced shadows at their lowest. Lite: sun shadows medium, the rest low. "
MISSING = "Both refit moving objects every other frame. "
SUFFIX = "Full: the title's own (default)."
DETAILS = [
    "assertion `left == right` failed: ray_tracing",
    f'  left: Some("{PREFIX}{SUFFIX}")',
    f' right: Some("{PREFIX}{MISSING}{SUFFIX}")',
]
WARNING = ("Known ray_tracing text mismatch in the English catalog. "
           "The menu test ran and failed only on the documented missing sentence. "
           "Review engine/locales/en.json before publishing.")


def known_failure(code, lines):
    if code != 101:
        return False
    panics = [i for i, line in enumerate(lines) if "panicked at " in line]
    if len(panics) != 1:
        return False
    i = panics[0]
    source = lines[i].replace(chr(92), "/")
    if not re.fullmatch(r"thread '" + re.escape(TEST) +
                        r"' (?:\(\d+\) )?panicked at crates/bogdy-hle/src/settings/menu\.rs:\d+:\d+:", source):
        return False
    if lines[i+1:i+4] != DETAILS:
        return False
    failed = [s for s in lines if s.startswith("test ") and s.endswith(" ... FAILED")]
    summaries = [s for s in lines if s.startswith("test result: FAILED.")]
    errors = [s for s in lines if s.startswith("error:") or s.startswith("error[")]
    return (
        failed == [f"test {TEST} ... FAILED"]
        and len(summaries) == 1
        and re.match(r"test result: FAILED\. \d+ passed; 1 failed;", summaries[0]) is not None
        and errors == ["error: test failed, to rerun pass `-p bogdy-hle --lib`", "error: 1 target failed:"]
        and [s.strip() for s in lines if s.strip()][-2:] == ["error: 1 target failed:", "`-p bogdy-hle --lib`"]
    )


def main():
    # Run every package once. Only the loader needs serial crash-report tests.
    loader = "suspect-loader"
    loader_code, _ = run_tests(CARGO + ["-p", loader, "--", "--test-threads=1"], "engine loader")
    code, _ = run_tests(CARGO + ["--workspace", "--exclude", loader], "remaining engine tests")
    return loader_code or code


if __name__ == "__main__":
    sys.exit(main())
