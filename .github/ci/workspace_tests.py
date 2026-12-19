"""Run Cargo in CI. Retry a silent test harness once, never a failed test."""
import codecs
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time

CARGO = ["cargo", "test", "--locked", "--no-fail-fast", "--color", "never"]
IDLE_SECONDS = 300
TIMEOUT = 124
HARNESS = re.compile(r"^(?:\s*(?:Running (?:unittests |tests[/\\])|Doc-tests )|running \d+ tests?\r?$)", re.M)
FAILURE = re.compile(
    r"^(?:error[:\[]|test .+ \.\.\. FAILED|test result: FAILED|failures:)"
    r"|panicked at |process didn't exit successfully", re.M
)


def describe(log):
    """Use libtest's partial line for a serial test, otherwise report progress."""
    groups = list(re.finditer(r"^running (\d+) tests?\r?$", log, re.M))
    if not groups:
        return "Waiting for the test harness"
    start = groups[-1]
    suite = log[start.end():]
    total = int(start[1])
    finished = re.findall(r"^test (.+?) \.\.\. (?:ok|ignored|FAILED)\b", suite, re.M)
    info = f"{len(finished)}/{total} results"
    pending = re.search(r"^test ([\w:.-]+) \.\.\. *\Z", suite, re.M)
    if pending:
        return f"{info}, running {pending[1][:160]}"
    if finished:
        last = re.sub(r"[^\w:.-]", "_", finished[-1])[:160]
        return f"{info}, last result {last}"
    return info


def stop_tree(process):
    """Stop only this attempt's Cargo process and its test helpers."""
    if process.poll() is not None:
        return
    if os.name == "nt":
        taskkill = Path(os.environ["SystemRoot"]) / "System32" / "taskkill.exe"
        subprocess.run([taskkill, "/PID", str(process.pid), "/T", "/F"],
                       check=True, timeout=30)
    else:
        os.killpg(process.pid, signal.SIGKILL)
    process.wait(timeout=15)


def attempt(cmd, idle):
    # Separate handles let us see a partial "test NAME ..." without waiting for
    # a newline. A slow compiler is covered by the job limit, not the idle timer.
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / "cargo.log"
        with path.open("wb") as out, path.open("rb") as reader:
            proc = subprocess.Popen(cmd, stdout=out, stderr=subprocess.STDOUT,
                                    start_new_session=(os.name != "nt"))
            decoder = codecs.getincrementaldecoder("utf-8")(errors="replace")
            log = ""
            active = False
            last = time.monotonic()
            try:
                while True:
                    done = proc.poll() is not None
                    chunk = reader.read()
                    if chunk or done:
                        text = decoder.decode(chunk, final=done)
                        print(text, end="", flush=True)
                        log += text
                        last = time.monotonic()
                        if not active:
                            active = bool(HARNESS.search(log))
                    if done:
                        return proc.returncode, log
                    if active and time.monotonic() - last >= idle:
                        stop_tree(proc)
                        # Include any output that raced with cancellation.
                        log += decoder.decode(reader.read(), final=True)
                        return None, log
                    time.sleep(min(0.25, idle / 5))
            finally:
                if proc.poll() is None:
                    stop_tree(proc)


def run_tests(cmd, group, idle=IDLE_SECONDS):
    for number in (1, 2):
        print(f"Running {group} (attempt {number}/2)", flush=True)
        code, log = attempt(cmd, idle)
        if code is not None:
            return code, log.splitlines()
        retry = number == 1 and not FAILURE.search(log)
        action = "Retrying once" if retry else "Stopping without a retry"
        message = f"{group} was silent for {idle}s. {describe(log)}. {action}."
        level = "warning" if retry else "error"
        print(f"\n::{level} title=Rust test inactivity::{message}", flush=True)
        if os.getenv("GITHUB_STEP_SUMMARY"):
            with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a", encoding="utf-8") as summary:
                summary.write(f"\n### Test inactivity (attempt {number})\n\n{message}\n")
        if not retry:
            # Never pass a partial log to the catalog warning policy.
            return TIMEOUT, []
        if cmd[0] == "cargo" and "--" not in cmd:
            # A second stall should identify one test even in a parallel suite.
            cmd = cmd + ["--", "--test-threads=1"]


if __name__ == "__main__":
    sys.exit(run_tests(CARGO + ["--workspace"], "launcher")[0])
