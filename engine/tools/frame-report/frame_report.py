"""Summarize Suspect windows. A median of window P95s is not a global percentile."""
import argparse
import csv
from datetime import datetime, timezone
import json
from pathlib import Path
import re
import statistics

HOST = {
    "ms": r"fps, ([\d.]+) ms/frame",
    "prep": r"\(([\d.]+) ms preparing",
    "draws": r"(\d+) draws/frame",
    "dropped": r"dropped per frame: ([\d.]+)",
}
CARD = {
    "gpu": r"graphics queue ([\d.]+) ms",
    "unsent": r"a submission not yet sent ([\d.]+)",
    "queued": r"a submission sent and not begun ([\d.]+)",
    "copy_wait": r"behind a wait for the copy queue ([\d.]+)",
    "bvh": r"ray-tracing structure builds ([\d.]+)",
}

FG_STATE = re.compile(
    r"\bfg_state backend=(\S+) req_mult=(\d+) eff_mult=(\d+) "
    r"presented_per_real=(\d+(?:\.\d+)?) status=(\S+)"
)


def number(line, pattern):
    match = re.search(pattern, line)
    return float(match[1]) if match else None


def timestamp(text):
    """Parse an explicitly zoned log or CLI timestamp at microsecond precision."""
    match = re.fullmatch(
        r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d{1,6}))?(Z|[+-](?:[01]\d|2[0-3]):[0-5]\d)",
        text,
    )
    if not match:
        raise ValueError(f"expected ISO timestamp with Z or ±HH:MM, got {text!r}")
    clock, fraction, zone = match.groups()
    # Python 3.9 needs a numeric offset and a three- or six-digit fraction.
    if fraction:
        clock += "." + fraction.ljust(6, "0")
    try:
        return datetime.fromisoformat(clock + zone.replace("Z", "+00:00")).astimezone(timezone.utc)
    except (ValueError, OverflowError) as exc:
        raise ValueError(f"invalid timestamp {text!r}") from exc


def selected_time(line, lineno, start, end):
    try:
        instant = timestamp(line.split(maxsplit=1)[0])
    except ValueError as exc:
        raise ValueError(f"line {lineno}: {exc}") from exc
    if (start is not None and instant < start) or (end is not None and instant >= end):
        return None
    return instant


def record_fg(states, match):
    backend, requested, effective, presented, status = match.groups()
    requested, effective = int(requested), int(effective)
    key = (backend, requested, effective, status)
    ratio = float(presented)
    if key not in states:
        states[key] = dict(
            backend=backend, req_mult=requested, eff_mult=effective, status=status,
            samples=0, presented_per_real_min=ratio, presented_per_real_max=ratio,
        )
    group = states[key]
    group["samples"] += 1
    group["presented_per_real_min"] = min(group["presented_per_real_min"], ratio)
    group["presented_per_real_max"] = max(group["presented_per_real_max"], ratio)


def windows(lines, start=None, end=None, *, fg_states=None):
    row = None
    for lineno, raw in enumerate(lines, 1):
        line = re.sub(r"\x1b\[[0-9;]*m", "", raw)
        if fg_states is not None and "fg_state " in line:
            fg = FG_STATE.search(line)
            if fg and selected_time(line, lineno, start, end) is not None:
                record_fg(fg_states, fg)
            continue
        if "times between presents over " in line:
            if row and row.get("ms"):
                yield row
            row = None
            instant = selected_time(line, lineno, start, end)
            if instant is None:
                continue
            count = number(line, r"presents over (\d+)")
            if not count or any(number(line, key + r" ([\d.]+)") is None
                                for key in ("median", "95th percentile", "longest")):
                continue
            row = dict(
                utc=instant.isoformat().replace("+00:00", "Z"),
                frames=int(count),
                p50=number(line, r"median ([\d.]+)"),
                p95=number(line, r"95th percentile ([\d.]+)"),
                worst=number(line, r"longest ([\d.]+)"),
            )
        elif row and "dropped per frame:" in line and "ms" not in row:
            row.update({k: number(line, p) for k, p in HOST.items()})
        elif row and "card's time by what ran" in line:
            count = number(line, r"per frame over (\d+) frames")
            if count == row["frames"]:
                row.update({k: number(line, p) for k, p in CARD.items()})
    if row and row.get("ms"):
        yield row


def summarize(rows):
    if not rows:
        raise ValueError("No matching complete windows")

    def average(key):
        # Only the heaviest zones are printed. Missing is different from zero.
        pairs = [(r[key], r["frames"]) for r in rows if r.get(key) is not None]
        if not pairs:
            return None
        return round(sum(x * w for x, w in pairs) / sum(w for _, w in pairs), 3)

    metrics = {k: average(k) for k in (*HOST, *CARD)}
    return dict(
        start=rows[0]["utc"],
        end=rows[-1]["utc"],
        windows=len(rows),
        frames=sum(r["frames"] for r in rows),
        fps=round(1000 / metrics["ms"], 2),
        median_window_p95=statistics.median(r["p95"] for r in rows),
        worst=max(r["worst"] for r in rows),
        **metrics,
        coverage={k: sum(r.get(k) is not None for r in rows) for k in metrics},
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("log", type=Path)
    parser.add_argument("start", help="inclusive ISO timestamp with Z or a numeric offset")
    parser.add_argument("end", help="exclusive ISO timestamp with Z or a numeric offset")
    parser.add_argument("output", type=Path)
    parser.add_argument("--fg-state", action="store_true", help="Include sampled frame generation states in the JSON")
    args = parser.parse_args()
    fg_states = {} if args.fg_state else None
    try:
        start, end = timestamp(args.start), timestamp(args.end)
        if start >= end:
            parser.error("start must be earlier than end")
        with args.log.open(encoding="utf-8", errors="replace") as src:
            rows = list(windows(src, start, end, fg_states=fg_states))
    except (ValueError, OSError) as exc:
        parser.error(str(exc))
    if not rows:
        parser.error("No complete windows in this UTC range")
    result = summarize(rows)
    if fg_states is not None:
        result["fg_states"] = list(fg_states.values())
    if any(args.output.with_suffix(ext).exists() for ext in (".csv", ".json")):
        parser.error("Choose a new output name")
    with args.output.with_suffix(".csv").open("x", newline="", encoding="utf-8") as dest:
        writer = csv.DictWriter(dest, fieldnames=list(dict.fromkeys(k for r in rows for k in r)))
        writer.writeheader()
        writer.writerows(rows)
    out = json.dumps(result, indent=2)
    with args.output.with_suffix(".json").open("x", encoding="utf-8") as dest:
        dest.write(out + "\n")
    print(out)
