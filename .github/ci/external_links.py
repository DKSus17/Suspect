"""Check public links on main. Never fetch PR-provided URLs or use credentials."""
from collections import Counter
from pathlib import Path
import re
import sys
import time
from urllib.error import HTTPError, URLError
from urllib.parse import urldefrag, urlsplit
from urllib.request import build_opener, HTTPRedirectHandler, Request

HOSTS = {
    "github.com", "img.shields.io", "fluxer.gg", "buymeacoffee.com", "www.tiktok.com", "x.com",
    "aka.ms", "developer.microsoft.com", "dksus17.github.io", "suspect.es",
}
PAGES = [*Path(".").glob("*.md"), *Path("docs").glob("*.md"),
         *Path(".github/ISSUE_TEMPLATE").glob("*.yml"), Path(".github/PULL_REQUEST_TEMPLATE.md")]


class NoRedirects(HTTPRedirectHandler):
    def redirect_request(self, *args):
        return None


def status(url, method):
    req = Request(url, method=method, headers={"User-Agent": "Suspect-docs-link-check/1.0"})
    try:
        # Only check the documented endpoint. Never follow a signed asset URL.
        with build_opener(NoRedirects).open(req, timeout=10) as response:
            return response.status
    except HTTPError as exc:
        exc.close()
        return exc.code
    except (TimeoutError, URLError, OSError):
        return 0


def check(url):
    parsed = urlsplit(url)
    if parsed.scheme != "https" or parsed.netloc not in HOSTS:
        return "review", "unlisted destination"
    code = status(url, "HEAD")
    if not 200 <= code < 400:
        time.sleep(1)
        code = status(url, "GET")
    if 200 <= code < 300:
        return "ok", str(code)
    if 300 <= code < 400:
        return "redirect", str(code)
    if code in (404, 410):
        return "broken", str(code)
    return "review", str(code or "connection error")


def main():
    urls = {}
    for page in PAGES:
        text = re.sub(r"^```.*?^```", "", page.read_text(encoding="utf-8"), flags=re.M | re.S)
        for link in re.findall(r"https?://[^\s)<>\"']+", text):
            url = urldefrag(link.replace("&amp;", "&"))[0]
            if urlsplit(url).hostname not in ("127.0.0.1", "localhost"):
                urls.setdefault(url, page)
    counts = Counter()
    for url, page in sorted(urls.items()):
        result, reason = check(url)
        counts[result] += 1
        level = {"broken": "::error::", "review": "::warning::"}.get(result, "")
        print(f"{level}{page} | {result} ({reason}) | {url}", flush=True)
    print(f"Checked {len(urls)} destinations. {dict(counts)}")
    if not urls or counts["broken"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
