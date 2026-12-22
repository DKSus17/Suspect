# SPDX-License-Identifier: GPL-3.0-or-later
"""Builds a workspace's tests once and runs the test programs side by side.

    python probar.py <workspace folder> <target folder> <report.json> [-p crate ...] [--jobs N] [--side N]

Every program runs as `cargo test` runs it (its package's folder and variables). A test that fails is run
again alone, so that one that only fails under load is told apart from a real failure.
"""
import argparse
import concurrent.futures as cf
import json
import os
import re
import subprocess
import time
from pathlib import Path

FAILED = re.compile(r"^test (.+?) \.\.\. FAILED", re.M)
RESULT = re.compile(r"test result: .*?(\d+) passed; (\d+) failed; (\d+) ignored")


def run(program, args, cwd, env, limit):
    try:
        p = subprocess.run([program, *args], cwd=cwd, env=env, capture_output=True, timeout=limit, stdin=subprocess.DEVNULL)
        return p.returncode, (p.stdout + b"\n" + p.stderr).decode("utf-8", "replace")
    except subprocess.TimeoutExpired as e:
        return "timeout", ((e.stdout or b"") + (e.stderr or b"")).decode("utf-8", "replace")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("workspace")
    a.add_argument("target")
    a.add_argument("report")
    a.add_argument("-p", action="append", default=[])
    a.add_argument("--jobs", type=int, default=8)
    a.add_argument("--side", type=int, default=3)
    a.add_argument("--limit", type=int, default=900)
    a = a.parse_args()
    # No debug information: less memory and time, the same tests.
    env = {**os.environ, "CARGO_TARGET_DIR": str(Path(a.target).resolve()), "CARGO_PROFILE_DEV_DEBUG": "0", "CARGO_PROFILE_TEST_DEBUG": "0"}
    start = time.time()
    which = sum((["-p", p] for p in a.p), []) or ["--workspace"]
    build = subprocess.run(["cargo", "test", *which, "--offline", "--no-run", "--no-fail-fast", "-j", str(a.jobs), "--message-format=json-render-diagnostics"],
                           cwd=a.workspace, env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    if build.returncode:
        print(build.stderr[-6000:])
        raise SystemExit("the tests do not build")
    built = time.time() - start
    programs = []
    for line in build.stdout.splitlines():
        m = json.loads(line) if line.startswith("{") else {}
        if m.get("reason") == "compiler-artifact" and m.get("executable") and m["profile"]["test"]:
            programs.append((m["target"]["name"], "/".join(m["target"]["kind"]), m["executable"], Path(m["manifest_path"])))
    print(f"built in {built:.0f} s, {len(programs)} test programs", flush=True)

    def one(entry):
        name, kind, program, manifest = entry
        package = manifest.parent
        e = {**env, "CARGO_MANIFEST_DIR": str(package), "CARGO_MANIFEST_PATH": str(manifest), "CARGO_PKG_NAME": package.name}
        t = time.time()
        code, out = run(program, [], package, e, a.limit)
        failed = FAILED.findall(out)
        real = {}
        for test in failed:
            again, text = run(program, ["--exact", test], package, e, 300)
            if again != 0:
                real[test] = text[-1500:]
        # A test may run other test programs and show their results: the program's own comes last.
        m = (list(RESULT.finditer(out)) or [None])[-1]
        row = {"program": f"{package.name}:{name} ({kind})", "code": code, "passed": int(m[1]) if m else None,
               "failed": sorted(real), "only_under_load": sorted(set(failed) - set(real)), "ignored": int(m[3]) if m else None,
               "seconds": round(time.time() - t, 1), "text": real if m else {"output": out[-1500:]}}
        print(f"{row['seconds']:7.1f} s  {row['program']}: {row['passed']} passed, {len(row['failed'])} failed, "
              f"{len(row['only_under_load'])} only under load, {row['ignored']} ignored" + ("" if m else f"  NO RESULT ({code})"), flush=True)
        return row

    # The longest first is not known: the libraries hold most tests.
    programs.sort(key=lambda p: "lib" not in p[1])
    with cf.ThreadPoolExecutor(a.side) as pool:
        rows = list(pool.map(one, programs))
    Path(a.report).write_text(json.dumps(rows, indent=1, ensure_ascii=False), encoding="utf-8")
    print(f"TOTAL {sum(r['passed'] or 0 for r in rows)} passed, {sum(len(r['failed']) for r in rows)} failed, "
          f"{sum(r['passed'] is None for r in rows)} without result, {time.time() - start:.0f} s")
    for r in rows:
        for t in r["failed"]:
            print("FAILED", r["program"], t)


if __name__ == "__main__":
    main()
