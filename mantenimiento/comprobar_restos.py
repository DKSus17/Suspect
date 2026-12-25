# SPDX-License-Identifier: GPL-3.0-or-later
"""Lists every place where the upstream names are left, in file names, text and programs (ASCII and UTF-16).

    python comprobar_restos.py <folder or file> [...]

Credits and references to other people's repositories have to stay (GPL-3.0), so they are listed apart.
Exits with 1 when something else is left.
"""
import re
import sys
from pathlib import Path

SKIP = {"target", ".git", "node_modules"}
NAME = re.compile(rb"(?<!so)larp|larp(?!anel)", re.I)  # not "solarpanel"
WIDE = re.compile(rb"l\0a\0r\0p\0", re.I)
SPELLED = re.compile(rb"b'L' as u16, b'A' as u16, b'R' as u16, b'P' as u16")
CREDIT = re.compile(
    rb"larp ?city|rickestrickster/larp|crates/larp-gpu/src/(?:dlssrr\.rs|rr/)|larp-frontier|larp #\d{3,5}|GPL-3\.0, as larp"
    rb"|larp-more-better|LARP-SpotifyRadio|Amelo32's larp"
    rb"|crates/larp-loader/src/script_guard\.rs|crates/larp-hle/src/mapmark\.rs|LinkoArts fork of larp|clancy-larp by ka1qux|larp-huang|larp-dilih"
    rb"|VODKA has it \(`larp-ultrawide`\)|LarpCeption", re.I)
# Whole files that are credits, and VISE's own programs, which are other people's and shipped as they are.
CREDIT_FILES = re.compile(r"(^|/)(payload/plugins/vise-|docs/upstream/|NOTICE\.md$|CREDITS\.md$|licenses?/|SOURCE\.txt$|LEEME\.md$|README\.md$)")


def main():
    left, credits, files = [], [], 0
    for root in map(Path, (a for a in sys.argv[1:] if a != "-v")):
        found = [root] if root.is_file() else [p for p in root.rglob("*") if not SKIP & set(p.parts)]
        for p in found:
            shown = p.name if p == root else p.relative_to(root).as_posix()
            if re.search("larp", p.name, re.I):
                left.append(f"{shown}: file name")
            if not p.is_file():
                continue
            files += 1
            data = p.read_bytes()
            if not (NAME.search(data) or WIDE.search(data) or SPELLED.search(data)):
                continue
            program = p.suffix.lower() in (".exe", ".dll")
            for i, line in enumerate([data] if program else data.split(b"\n"), 1):
                for pattern in (NAME, WIDE, SPELLED):
                    for m in pattern.finditer(line):
                        near = line[max(0, m.start() - 70): m.end() + 70]
                        text = "".join(chr(c) if 32 <= c < 127 else "." for c in near)
                        spot = f"{shown}:{hex(m.start()) if program else i}: {text}"
                        credit = CREDIT_FILES.search(shown) or CREDIT.search(line[max(0, m.start() - 40): m.end() + 40])
                        (credits if credit else left).append(spot)
    for spot in left[:200]:
        print(spot)
    print(f"{files} files, {len(left)} left, {len(credits)} in credits")
    if "-v" in sys.argv:
        print(*credits, sep="\n")
    return 1 if left else 0


if __name__ == "__main__":
    sys.exit(main())
