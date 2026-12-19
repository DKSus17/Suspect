"""Publish the same tested files twice. No deletion, forced Git updates or asset replacement."""
import base64
import json
import os
import subprocess
import sys
import time
import uuid
from pathlib import Path
from urllib.error import HTTPError, URLError
from urllib.request import Request, urlopen

from release_files import GH, VB, TAG, check, notes, sha, verify, version

API = {GH: "https://api.github.com/repos/DKSus17/Suspect",
       VB: "https://git.victorybogdy.com/api/v1/repos/victory-bogdy/victory-suspect"}
UPLOAD = "https://uploads.github.com/repos/DKSus17/Suspect/releases"
BOT = "suspect-releases"


def request(url, host=None, method="GET", body=None, content="application/json", binary=False):
    # Credentials never follow asset redirects to storage/CDN endpoints.
    req = Request(url, method=method, data=body)
    req.add_header("User-Agent", "VIctory-Suspect-Release/1.0 (+https://github.com/DKSus17/Suspect)")
    req.add_header("Accept", "application/octet-stream" if binary else "application/json")
    if body is not None:
        req.add_header("Content-Type", content)
    if host:
        if host == GH:
            check(url.startswith((API[GH] + "/", UPLOAD + "/")), "Unexpected GitHub endpoint")
            auth = "Bearer " + os.environ["GH_TOKEN"].strip()
        else:
            check(host == VB and url.startswith((API[VB] + "/", "https://git.victorybogdy.com/attachments/")),
                  "Unexpected Gitea endpoint")
            auth = "token " + os.environ["BOGDY_RELEASE_TOKEN"].strip()
        req.add_unredirected_header("Authorization", auth)
    for attempt in range(4):
        try:
            with urlopen(req, timeout=180) as response:
                return response.read() if binary else json.load(response)
        except (URLError, TimeoutError) as exc:
            code = getattr(exc, "code", 0)
            if method != "GET" or attempt == 3 or code in (401, 403, 422):
                raise RuntimeError(f"{method} failed ({code or 'network'}) for {url.split('?')[0]}") from None
            time.sleep(2 ** attempt)


def api(host, endpoint, data=None, method="GET"):
    payload = json.dumps(data).encode() if data is not None else None
    return request(API[host] + "/" + endpoint, host, method, payload)


def git(*args, env=None):
    return subprocess.check_output(["git", *args], env=env, text=True).strip()


def sync(tag, commit):
    # Only advance main along its own history. Never replace a remote tag.
    token = os.environ["BOGDY_RELEASE_TOKEN"].strip()
    basic = base64.b64encode(f"{BOT}:{token}".encode()).decode()
    env = dict(os.environ, GIT_TERMINAL_PROMPT="0", GIT_CONFIG_COUNT="2",
               GIT_CONFIG_KEY_0=f"http.{VB}.git.extraHeader",
               GIT_CONFIG_VALUE_0="Authorization: Basic " + basic,
               GIT_CONFIG_KEY_1="http.followRedirects", GIT_CONFIG_VALUE_1="false")
    remote = VB + ".git"
    git("fetch", "--no-tags", remote, "refs/heads/main", env=env)
    other = git("rev-parse", "FETCH_HEAD")
    tagref = "refs/tags/" + tag
    refs = {ref: oid for oid, ref in (line.split() for line in git(
        "ls-remote", remote, tagref, tagref + "^{}", env=env).splitlines())}
    existing = refs.get(tagref + "^{}", refs.get(tagref))
    check(existing in (None, commit), "Different mirror tag already exists")
    common = git("merge-base", other, commit)
    check(common in (commit, other), "Mirror history diverged")
    changes = []
    if common == other and other != commit:
        changes.append(f"{commit}:refs/heads/main")
    if existing is None:
        changes.append(f"{tagref}:{tagref}")
    if changes:
        git("push", "--atomic", remote, *changes, env=env)
    check(api(VB, "tags/" + tag)["commit"]["sha"] == commit, "Mirror tag mismatch")


def find(host, tag):
    # Both APIs include drafts when read by a writer.
    for page in range(1, 101):
        query = "per_page=50" if host == GH else "limit=50"
        batch = api(host, f"releases?{query}&page={page}")
        if not batch:
            return None
        for row in batch:
            if row["tag_name"] == tag:
                return row
    raise RuntimeError("Too many release pages to rule out a duplicate")


def ensure_version(tag, latest):
    current = latest["tag_name"]
    check(TAG.fullmatch(current), "Unexpected latest version")
    def numbers(value):
        return tuple(map(int, value.split("-")[0][1:].split(".")))
    check(tag == current or numbers(tag) > numbers(current), "Refusing an older version")


def stage(host, tag, commit, prior):
    marker = f"<!-- suspect-release {commit} -->"
    if prior:
        check(marker in (prior.get("body") or ""), "Existing manual release or different commit")
        check(prior["prerelease"] == ("-" in tag), "Release channel mismatch")
        return prior
    payload = dict(name=f"VIctory Suspect {tag} (NVIDIA Edition)", tag_name=tag,
                   target_commitish=commit, draft=True, prerelease="-" in tag,
                   body=notes(tag, host) + "\n\n" + marker)
    row = api(host, "releases", payload, "POST")
    check(row["draft"] and row["tag_name"] == tag, "Unexpected draft")
    return row


def upload(host, rid, file):
    name = file.name
    if host == GH:
        return request(f"{UPLOAD}/{rid}/assets?name={name}", host, "POST",
                       file.read_bytes(), "application/octet-stream")
    boundary = uuid.uuid4().hex
    header = (f'--{boundary}\r\nContent-Disposition: form-data; name="attachment"; filename="{name}"\r\n'
              'Content-Type: application/octet-stream\r\n\r\n').encode()
    body = header + file.read_bytes() + f"\r\n--{boundary}--\r\n".encode()
    return request(f"{API[VB]}/releases/{rid}/assets?name={name}", host, "POST",
                   body, "multipart/form-data; boundary=" + boundary)


def fill(host, row, folder, hashes):
    rid = int(row["id"])
    found = {item["name"]: item for item in row.get("assets") or []}
    check(len(found) == len(row.get("assets") or []) and found.keys() <= hashes.keys(), "Unexpected assets")
    for name, digest in hashes.items():
        if name not in found:
            check(row["draft"], "Cannot append to a public release")
            found[name] = upload(host, rid, folder / name)
        item = found[name]
        check(item["name"] == name and item["size"] == (folder / name).stat().st_size,
              f"Wrong uploaded asset {name}")
        if host == GH:
            data = request(API[GH] + "/releases/assets/" + str(int(item["id"])), GH, binary=True)
        else:
            asset_id = uuid.UUID(item["uuid"])
            data = request(f"https://git.victorybogdy.com/attachments/{asset_id}", VB, binary=True)
        check(sha(data) == digest, f"Stored bytes differ on {host} for {name}")
        print(f"Verified {host} / {name}", flush=True)


def publish(host, row, tag, hashes):
    if row["draft"]:
        payload = {"draft": False}
        if host == GH:
            payload["make_latest"] = "false" if "-" in tag else "true"
        live = api(host, f"releases/{int(row['id'])}", payload, "PATCH")
        check(not live["draft"] and live["tag_name"] == tag, "Release did not go live")
    for name, digest in hashes.items():
        link = f"{host}/releases/download/{tag}/{name}"
        check(sha(request(link, binary=True)) == digest, f"Public download mismatch for {link}")
    print(f"Verified public downloads on {host} for {tag}", flush=True)


def distribute(tag, commit, folder, hashes):
    hosts = (VB, GH)
    for host in hosts:
        ensure_version(tag, api(host, "releases/latest"))
    previous = {host: find(host, tag) for host in hosts}
    for row in previous.values():
        if row:
            check(f"<!-- suspect-release {commit} -->" in (row.get("body") or ""), "Existing release is not ours")
    sync(tag, commit)
    drafts = {host: stage(host, tag, commit, previous[host]) for host in hosts}
    for host in hosts:
        fill(host, drafts[host], folder, hashes)
    # The launcher must be able to fetch the engine before GitHub offers it.
    for host in hosts:
        publish(host, drafts[host], tag, hashes)


def main():
    check(os.environ["GITHUB_REPOSITORY"] == "DKSus17/Suspect" and os.environ["GITHUB_EVENT_NAME"] == "push",
          "Only a tag push in the canonical repository can publish")
    tag = version()
    check(os.environ["GITHUB_REF"] == "refs/tags/" + tag, "Expected matching version tag")
    commit = git("rev-parse", "HEAD")
    check(commit == os.environ["GITHUB_SHA"] == git("rev-parse", f"refs/tags/{tag}^{{commit}}"),
          "Wrong tag or revision")
    git("merge-base", "--is-ancestor", commit, "origin/main")
    check(os.environ.get("BOGDY_RELEASE_TOKEN", "").strip(), "Missing environment token")
    folder = Path(sys.argv[1])
    hashes = verify(folder, tag)
    distribute(tag, commit, folder, hashes)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf8") as file:
        for host in (GH, VB):
            print(f"- [{tag}]({host}/releases/tag/{tag}) · {len(hashes)} verified downloads", file=file)


if __name__ == "__main__":
    main()
