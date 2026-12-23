"""Validate release assets in memory. Never unpack or execute downloads."""
import hashlib
import json
import os
import re
import subprocess

repo = os.environ["GITHUB_REPOSITORY"]


def api(endpoint, *options):
    return subprocess.check_output(["gh", "api", f"repos/{repo}/{endpoint}", *options])


def verify(asset):
    data = api(f"releases/assets/{int(asset['id'])}", "-H", "Accept: application/octet-stream")
    digest = hashlib.sha256(data).hexdigest()
    if len(data) != asset["size"] or asset.get("digest") not in (None, "sha256:" + digest):
        raise ValueError(f"GitHub size or digest mismatch for {asset['name']}")
    return data, digest


pages = json.loads(api("releases?per_page=100", "--paginate", "--slurp"))
tags = {r["tag_name"]: r for page in pages for r in page if not r["draft"] and re.fullmatch(r"v\d+\.\d+\.\d+", r["tag_name"])}
for tag in {"v1.0.0", "v1.0.1", "v1.1.0"}:
    if tag not in tags:
        raise ValueError(f"Missing published release {tag}")
for tag, release in tags.items():
    api("git/ref/tags/" + tag)
    files = {a["name"]: a for a in release["assets"]}
    manifest, _ = verify(files.pop("SHA256SUMS.txt"))
    hashes = {}
    for line in manifest.decode("utf-8-sig").splitlines():
        if not line.strip():
            continue
        row = re.fullmatch(r"([a-fA-F0-9]{64})\s+\*?([^/\\]+)", line)
        if not row or row[2] in hashes:
            raise ValueError(f"{tag}: invalid or duplicate checksum entry")
        hashes[row[2]] = row[1].lower()
    required = {"VIctory-Suspect-Launcher.exe", f"VIctory-Suspect-{tag}.zip", f"VIctory-Suspect-{tag}-source.zip"}
    if tag.startswith("v2."):
        required.remove(f"VIctory-Suspect-{tag}.zip")
        required.update({f"VIctory-Suspect-Engine-{tag[1:]}.zip", "stable.json", "stable.json.sig",
                         f"VIctory-Suspect-{tag}-licenses.zip", "README.txt", "LEEME.txt"})
    if set(hashes) != set(files) or not required.issubset(files):
        raise ValueError(f"{tag}: manifest and release file list disagree or a required asset is missing")
    for name, asset in files.items():
        if verify(asset)[1] != hashes[name]:
            raise ValueError(f"{tag}: checksum mismatch for {name}")
    print(f"{tag}: verified {len(files)} assets against SHA256SUMS.txt")
