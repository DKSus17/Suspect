"""Verify the Pages bundle without downloading anything or executing site code."""
from html.parser import HTMLParser
from pathlib import Path
import json
import re
from urllib.parse import quote, urlsplit
from xml.etree import ElementTree


class Site(HTMLParser):
    def __init__(self):
        super().__init__()
        self.ids = set()
        self.references = set()

    def handle_starttag(self, tag, attrs):
        values = dict(attrs)
        if "id" in values:
            key = values["id"]
            if key in self.ids:
                raise ValueError(f"Duplicate ID: {key}")
            self.ids.add(key)
        for key in ("src", "href", "data-image"):
            if key in values:
                self.references.add(values[key])
        for key in ("srcset", "imagesrcset"):
            if key in values:
                self.references.update(entry.split()[0] for entry in values[key].split(","))
        if tag == "img" and "alt" not in values:
            raise ValueError("Missing image description")
        if tag == "html" and values.get("lang") != "en":
            raise ValueError("Expected an English site")


root = Path("site").resolve()
allowed = {".html", ".css", ".js", ".woff2", ".png", ".txt", ".svg", ".webp", ".ico",
           ".webmanifest", ".json", ".xml"}
for path in root.rglob("*"):
    if path.is_symlink() or (path.is_file() and path.suffix not in allowed):
        raise ValueError(f"Unexpected file in site bundle: {path.name}")

home = "https://dksus17.github.io/Suspect/"
manifest = json.loads((root / "manifest.webmanifest").read_text(encoding="utf-8"))
sitemap = ElementTree.parse(root / "sitemap.xml")
if sitemap.findtext(".//{*}loc") != home or manifest["lang"] != "en":
    raise ValueError("Check sitemap or app manifest")

for page in root.glob("*.html"):
    site = Site()
    html = page.read_text(encoding="utf-8")
    site.feed(html)
    site.close()
    if page.name == "index.html":
        for path in root.glob("*.css"):
            site.references.update(re.findall(r"""url\(["']?([^"')]+)""", path.read_text(encoding="utf-8")))
        site.references.update(icon["src"] for icon in manifest["icons"])
        schema = json.loads(html.split('<script type="application/ld+json">')[1].split("</script>")[0])
        if schema["url"] != home or not schema["image"].startswith(home):
            raise ValueError("Check canonical software links")
        site.references.add(schema["image"][len(home):])
    for ref in sorted(site.references):
        url = urlsplit(ref)
        if url.scheme == "https" and url.netloc:
            continue
        if ref.startswith("#") and ref[1:] in site.ids:
            continue
        target = url.path.removeprefix("/Suspect/")
        if url.path == "/Suspect/":
            target = "index.html"
        path = (root / target).resolve()
        if url.scheme or url.netloc or not path.is_relative_to(root) or not path.is_file():
            raise ValueError(f"{page.name}: unresolved reference {ref}")
    print(f"{page.name}: verified {len(site.references)} references and {len(site.ids)} IDs.")

data = json.loads((root / "catalog.json").read_text(encoding="utf-8"))
for release in data["releases"]:
    tag = release["tag"]
    if not re.fullmatch(r"v\d+\.\d+\.\d+", tag):
        raise ValueError("Invalid release tag")
    if not tag.startswith("v1."):
        required = {"VIctory-Suspect-Launcher.exe", f"VIctory-Suspect-Engine-{tag[1:]}.zip",
                    f"VIctory-Suspect-{tag}-source.zip", f"VIctory-Suspect-{tag}-licenses.zip",
                    "README.txt", "LEEME.txt", "SHA256SUMS.txt", "stable.json", "stable.json.sig"}
        if int(tag[1:].split(".")[0]) >= 3:
            # Suspect's names from 3.0.0 on. The launcher keeps the name of before too: 1.x and 2.x update from it.
            required = {"Suspect-Launcher.exe", "VIctory-Suspect-Launcher.exe",
                        f"Suspect-{tag}-source.zip", f"Suspect-{tag}-licenses.zip",
                        "README.txt", "LEEME.txt", "SHA256SUMS.txt", "stable.json", "stable.json.sig"}
            if not any(re.fullmatch(r"Suspect-Classic-[0-9.]+\.zip", item["name"]) for item in release["files"]):
                raise ValueError(f"Incomplete {tag} release: no Suspect Classic")
        missing = required.difference(item["name"] for item in release["files"])
        if missing:
            raise ValueError(f"Incomplete {tag} release: {sorted(missing)}")
    if tag == "v1.2.0":
        required = {
            "VIctory-Suspect-Launcher.exe", "VIctory-Suspect-v1.2.0.zip", "SHA256SUMS.txt",
            "VIctory-Suspect-Engine-1.2.0.zip", "VIctory-Suspect-Runtime-1.2.0.zip",
            "stable.json", "stable.json.sig",
        }
        missing = required.difference(item["name"] for item in release["files"])
        if missing:
            raise ValueError(f"Incomplete v1.2.0 release: {sorted(missing)}")
    for item in release["files"]:
        url = "https://github.com/DKSus17/Suspect/releases/download/" + tag + "/" + quote(item["name"])
        if (item["url"] != url or not re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9._+-]*", item["name"])
                or not re.fullmatch(r"[0-9a-f]{64}", item["sha"]) or item["size"] <= 0):
            raise ValueError(f"Invalid file in {tag}")
if not any(item["name"] == "VIctory-Suspect-Launcher.exe" for item in data["releases"][0]["files"]):
    raise ValueError("Missing latest launcher")
print("Checked release URLs, sizes and SHA-256 format.")
