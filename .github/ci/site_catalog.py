"""Build the public download index from GitHub metadata without running release assets."""
import json
import re
import subprocess
from datetime import datetime, timezone
from pathlib import Path
from urllib.parse import quote

REPO = "DKSus17/Suspect"


def api(path=""):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}{path}"]))


def pages(path):
    rows = json.loads(subprocess.check_output([
        "gh", "api", "--paginate", "--slurp", f"repos/{REPO}{path}"
    ]))
    return [entry for page in rows for entry in page]


def collect():
    latest = api("/releases/latest")["tag_name"]
    releases = []
    total = 0
    for release in pages("/releases?per_page=100"):
        tag = release["tag_name"]
        if release["draft"] or release["prerelease"] or not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
            continue
        files = []
        for asset in release["assets"]:
            name = asset["name"]
            if asset["state"] != "uploaded":
                continue
            total += asset["download_count"]
            if not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._+-]*", name):
                continue
            digest = asset.get("digest") or ""
            if not re.fullmatch(r"sha256:[0-9a-f]{64}", digest):
                raise ValueError(f"Missing SHA-256 for {tag}/{name}")
            url = f"https://github.com/{REPO}/releases/download/{tag}/{quote(name)}"
            if url != asset["browser_download_url"]:
                raise ValueError(f"Unexpected download host or path for {tag}/{name}")
            files.append(dict(name=name, size=asset["size"], sha=digest[7:], url=url))
        if not files:
            continue
        releases.append(dict(tag=tag, published=release["published_at"], files=files))
    releases.sort(key=lambda r: (r["tag"] == latest, r["published"]), reverse=True)
    if not releases or releases[0]["tag"] != latest:
        raise ValueError("No matching stable release")
    if not any(f["name"] == "VIctory-Suspect-Launcher.exe" for f in releases[0]["files"]):
        raise ValueError("Missing latest launcher")
    # Keep public report references only. Never copy free text, logs or usernames.
    reports = []
    for issue in pages("/issues?labels=benchmark&state=all&per_page=100"):
        if "pull_request" in issue or issue.get("state_reason") in {"not_planned", "duplicate"}:
            continue
        body = issue.get("body") or ""
        gpu = re.search(r"\b(?:RTX|GTX)\s?\d{4}(?:\s+Ti)?(?:\s+SUPER)?\b", body, re.I)
        resolution = re.search(r"\b(?:720p|900p|1080p|1440p|2160p|4K)\b", body, re.I)
        reports.append(dict(number=issue["number"], date=issue["created_at"],
                            gpu=gpu[0].upper() if gpu else "", resolution=resolution[0] if resolution else ""))
    return dict(updated=datetime.now(timezone.utc).isoformat(timespec="seconds"),
                downloads=total, stars=api()["stargazers_count"], releases=releases, reports=reports)


if __name__ == "__main__":
    data = collect()
    Path("site/catalog.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"Indexed {len(data['releases'])} stable releases and {len(data['reports'])} community reports.")
