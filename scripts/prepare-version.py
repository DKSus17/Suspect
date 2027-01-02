"""Prepare tracked version fields for a release. Never commit, tag or push."""
import argparse
import json
import os
from pathlib import Path
import re
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / ".github/ci"))
from release_files import TAG, check, version


def prepare(target, engine=True):
    os.chdir(ROOT)
    old = version()[1:]
    was = tomllib.loads(Path("engine/Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
    check(TAG.fullmatch("v" + target) and len(target) < 64, "Use a version such as 1.2.0 or 1.2.0-beta.1")
    check(target != old, "This version is already set")
    # The Linux launcher had versions of its own up to 1.1.0, and may be at the target before the others.
    linux = tomllib.loads(Path("launcher-linux/src-tauri/Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
    launchers = [("launcher", old)] + [("launcher-linux", linux)] * (linux != target)
    core, _, stage = target.partition("-")
    shown = f"{core} {stage.replace('.', ' ').capitalize()}".rstrip()
    changes = {}

    def replace(name, old, pattern, count):
        path = Path(name)
        original = path.read_text(encoding="utf-8")
        new, total = re.subn(pattern + re.escape(old) + r'(?=")', lambda m: m[1] + target, original, flags=re.M)
        check(total == count, f"Unexpected layout in {name}")
        changes[path] = new

    for folder, now in [("engine", was)] * engine + [(name + "/src-tauri", now) for name, now in launchers]:
        replace(folder + "/Cargo.toml", now, r'^(version = ")', 1)
        lock = folder + "/Cargo.lock"
        packages = tomllib.loads(Path(lock).read_text(encoding="utf8"))["package"]
        local = [re.escape(p["name"]) for p in packages if "source" not in p and p["version"] == now]
        check(local, f"No local crates found in {lock}")
        replace(lock, now, r'^(name = "(?:' + "|".join(local) + r')"\nversion = ")', len(local))

    for name, now in [(f"{folder}/{file}", now) for folder, now in launchers
                      for file in ("src-tauri/tauri.conf.json", "package.json", "package-lock.json")]:
        path = Path(name)
        original = path.read_text(encoding="utf-8")
        data = json.loads(original)
        data["version"] = target
        if name.endswith("package-lock.json"):
            data["packages"][""]["version"] = target
        new = original.replace(f'"version": "{now}"', f'"version": "{target}"', 2 if "package-lock" in name else 1)
        # A window's title that shows it follows, with the stage as a word. Since 3.0.0 neither launcher's has a number.
        for window in data.get("app", {}).get("windows", []):
            title = window["title"]
            window["title"] = re.sub(r"(?<=Suspect )\d.*", shown, title)
            new = new.replace(json.dumps(title), json.dumps(window["title"]))
        check(json.loads(new) == data, f"Unexpected layout in {name}")
        changes[path] = new

    for path, text in changes.items():
        path.write_text(text, encoding="utf-8", newline="\n")
        print(path)
    print(f"Prepared {version()}. Review these files before committing to main.")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("version", help="e.g. 1.2.0-beta.1")
    cli.add_argument("--keep-engine", action="store_true", help="Suspect Classic does not change: it keeps its number")
    args = cli.parse_args()
    prepare(args.version.removeprefix("v"), not args.keep_engine)
