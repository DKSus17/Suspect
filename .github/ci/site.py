"""Verify the Pages bundle without downloading anything or executing site code."""
from html.parser import HTMLParser
from pathlib import Path
import re
from urllib.parse import urlsplit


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
        if tag == "img" and "alt" not in values:
            raise ValueError("Missing image description")
        if tag == "html" and values.get("lang") != "en":
            raise ValueError("Expected an English site")


root = Path("site").resolve()
allowed = {".html", ".css", ".js", ".woff2", ".png", ".txt", ".svg", ".webp", ".ico"}
for path in root.rglob("*"):
    if path.is_symlink() or (path.is_file() and path.suffix not in allowed):
        raise ValueError(f"Unexpected file in site bundle: {path.name}")
site = Site()
site.feed((root / "index.html").read_text(encoding="utf-8"))
site.close()
css = (root / "style.css").read_text(encoding="utf-8")
site.references.update(re.findall(r"""url\(["']?([^"')]+)""", css))
for ref in sorted(site.references):
    url = urlsplit(ref)
    if url.scheme == "https" and url.netloc:
        continue
    if ref.startswith("#") and ref[1:] in site.ids:
        continue
    path = (root / url.path).resolve()
    if url.scheme or url.netloc or ref.startswith("/") or not path.is_relative_to(root) or not path.is_file():
        raise ValueError(f"Unresolved site reference: {ref}")
print(f"Verified {len(site.references)} distinct references and {len(site.ids)} IDs.")
