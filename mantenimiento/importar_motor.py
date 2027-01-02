# SPDX-License-Identifier: GPL-3.0-or-later
"""Imports a tag of the upstream engine into ./engine under Suspect's names.

    python importar_motor.py <upstream git checkout> <commit> <output folder>

The output folder must not exist: this script never overwrites a tree. It works on bytes (line endings,
BOMs and the one source file that holds a NUL stay as they are) and stops at the first site it does not
recognise, so a new upstream version is never renamed half-way.

Credits, licence texts and references to other people's repositories are kept word for word (GPL-3.0
sections 4 and 5). The upstream project's CREDITS.md and README.md go to docs/upstream unchanged.
"""
import io
import json
import re
import subprocess
import sys
import tarfile
from pathlib import Path

# Not part of the engine: the upstream launcher, its CI and its contributor guides.
LEFT_OUT = ("launcher/", ".github/", "AGENTS.md", "CONTRIBUTING.md")
VERBATIM = {"CREDITS.md": "docs/upstream/CREDITS.md", "README.md": "docs/upstream/README.md"}
RAW_SUFFIX = (".dxil", ".rootsig", ".bin", ".ttf", ".otf", ".sig", ".png", ".ico", ".rgba", ".dll", ".wav", ".opus")
RAW_NAMES = re.compile(r"(^|/)(LICENSE|LICENCE|COPYING|NOTICES?)([.-][^/]*)?$", re.I)


def wide(text):
    body = ", ".join(f"b'{c}' as u16" for c in text)
    return f"[\n        {body}, 0,\n    ]"


# Sites a text rename breaks without a compile error, or that need a fixed length. (file, old, new)
BY_HAND = [
    ("crates/larp-core/src/large_pages.rs", re.compile(
        rb"const ENV_WIDE: \[u16; 17\] = \[.*?\];", re.S),
        f"const ENV_WIDE: [u16; 20] = {wide('SUSPECT_LARGE_PAGES')};".encode()),
    ("crates/larp-core/src/large_pages.rs", re.compile(
        rb"const OPT_ENV_WIDE: \[u16; 16\] = \[.*?\];", re.S),
        f"const OPT_ENV_WIDE: [u16; 19] = {wide('SUSPECT_OPT_ACTIVE')};".encode()),
    ("apps/larp/src/nvprofile.rs", b".get(..11)", b".get(..14)"),
    ("apps/larp/src/nvprofile.rs", b'"Larp (shader heap)"', b'"VIctory Suspect (shader heap)"'),
    ("crates/larp-gpu/src/bug_bundle.rs", b".get(..11)", b".get(..14)"),
    ("crates/larp-hle/src/modules/gameinput.rs", b'id[..4].copy_from_slice(b"larp")', b'id[..7].copy_from_slice(b"suspect")'),
    ("apps/larp/src/cpu_guard.rs", b"[u8; 19] = *b\"LARP_NO_MESSAGEBOX", b"[u8; 22] = *b\"SUSPECT_NO_MESSAGEBOX"),
    ("apps/larp/src/cpu_guard.rs", b"[u8; 23] = *b\"larp: incompatible CPU", b"[u8; 26] = *b\"suspect: incompatible CPU"),
    ("apps/larp/src/precompile.rs", b'b"LARPPCM1"', b'b"SUSPPCM1"'),
    ("crates/larp-hle/src/modules/dstorage/store.rs", rb'b"larp dstorage\0\0\0"', b'b"suspect dstorage"'),
    ("crates/larp-pipeline/src/packfile.rs", rb'b"larp packdata\0\0\0"', b'b"suspect packdata"'),
    ("crates/larp-pipeline/src/packfile.rs", rb'b"larp packidx\0\0\0\0"', rb'b"suspect packidx\0"'),
    ("crates/larp-pipeline/src/packfile.rs", rb'b"larp packshd\0\0\0\0"', rb'b"suspect packshd\0"'),
    # The settings lock knows a running engine by its program name: the one of 3.0.0 on, and the one of before, which
    # the launcher of before shares up to its last part. The same rule is in the launcher's settings.rs (`is_engine`).
    ("crates/larp-hle/src/settings/boot.rs",
        b'name.starts_with("larp") && name.ends_with(".exe") && name != "larp-launcher.exe"',
        b'(name.starts_with("suspect-classic") || name.starts_with("victory-suspect")) && name.ends_with(".exe") && name != "victory-suspect-launcher.exe"'),
    # The program is one more crate of the layer for the diagnostics build's filter.
    ("crates/larp-core/src/logging.rs", b'"info,larp=debug"', b'"info,suspect=debug,victory_suspect=debug"'),
    ("apps/larp/Cargo.toml", b'name = "larp"\n',
        b'name = "larp"\ndefault-run = "victory-suspect"\n'),
    ("apps/larp/Cargo.toml", b"[dependencies]\n",
        b'[[bin]]\nname = "victory-suspect"\npath = "src/main.rs"\n\n[dependencies]\n'),
]

# Text kept as written: other people's repositories and issue numbers (credits), and "LMB" as a mouse button.
KEEP = [
    rb"[Ll]arp[Cc]ity(?:/larp)?(?:#\d+)?", rb"rickestrickster/larp", rb"`crates/larp-gpu/src/dlssrr\.rs`?",
    rb"larp-frontier/docs", rb"\blarp (?=#\d{3,5})", rb"GPL-3\.0, as larp",
    rb"LARP_LMB_MELEE", rb"LMB_MELEE", rb"lmb_melee", rb"swallow_lmb", rb"lmb_fires",
]
KEEP_IN = {
    "crates/larp-hle/src/mapmouse.rs": [rb"lmb", rb"LMB"],
    "crates/larp-hle/src/modules/gameinput/mouse.rs": [rb"\bLMB\b(?!\.TOML)"],
    "crates/larp-hle/src/modules/gameinput.rs": [rb"\bLMB\b"],
    "crates/larp-game/src/prompts.rs": [rb"\bLMB\b"],
    "crates/larp-gpu/src/cardmem/trim.rs": [rb"\bLMB's\b"],
    "docs/controls-and-input.md": [rb"\bLMB\b"],
    "docs/controls.example.ini": [rb"\bLMB\b"],
    "docs/environment-variables.md": [rb"unarmed, LMB\b"],
}
# A switch that is about the mouse button still loses the upstream prefix.
AFTER_KEEP = {b"LARP_LMB_MELEE": b"SUSPECT_LMB_MELEE"}

RULES = [
    # program files
    (rb"\blarp-launcher\.exe\b", b"suspect-launcher.exe"),
    (rb"(?<![\w-])larp(-znver5|-alderlake|-diag)?\.exe\b", rb"suspect-classic\1.exe"),
    # folders on disk (the engine's own code then asks suspect-core, which still knows VIctorySuspect: by hand)
    (rb"larp-epoch3-frontier", b"Suspect"),
    (rb'\.join\("larp"\)', b'.join("Suspect")'),
    (rb"%LOCALAPPDATA%\\larp\b", rb"%LOCALAPPDATA%\\Suspect"),
    (rb"larp-more-better", b"victory-suspect"),
    (rb"LarpMoreBetter", b"VictorySuspect"),
    # the shared settings file and its code
    (rb"\blmb\.toml", b"suspect.toml"),
    (rb"Lmb(?=[A-Z])", b"Unified"),
    (rb"LMB_", b"UNIFIED_"),
    (rb"lmb_", b"unified_"),
    (rb"_lmb\b", b"_unified"),
    (rb"_LMB\b", b"_UNIFIED"),
    (rb"\blmb\b", b"unified"),
    (rb"\bLMB\b", b"SUSPECT"),
    # everything else
    (rb"LARP", b"SUSPECT"),
    (rb"Larp", b"Suspect"),
    (rb"larp", b"suspect"),
]
RULES = [(re.compile(p), r) for p, r in RULES]

PATHS = [("settings/lmb_config.rs", "settings/unified_config.rs"), ("packaging/frontier-launcher/", "packaging/runtime/")]


def new_path(path):
    for old, new in PATHS:
        path = path.replace(old, new)
    return path.replace("larp", "suspect").replace("Larp", "Suspect")


def rename(path, data):
    kept = []

    def hide(m):
        kept.append(AFTER_KEEP.get(m.group(0), m.group(0)))
        return b"\x01K%d\x02" % (len(kept) - 1)

    for pattern in KEEP + KEEP_IN.get(path, []):
        data = re.sub(pattern, hide, data)
    data = data.replace(b"packaging/frontier-launcher", b"packaging/runtime")
    for pattern, to in RULES:
        data = pattern.sub(to, data)

    # A mask inside a mask: the last one made is the outer one.
    for i in range(len(kept) - 1, -1, -1):
        data = data.replace(b"\x01K%d\x02" % i, kept[i])
    return data


def main():
    source, commit, out = Path(sys.argv[1]), sys.argv[2], Path(sys.argv[3])
    if out.exists():
        sys.exit(f"{out} already exists")
    sha = subprocess.check_output(["git", "-C", str(source), "rev-parse", f"{commit}^{{commit}}"], text=True).strip()
    # The user's own autocrlf must not change the files' line endings.
    tar = subprocess.check_output(
        ["git", "-C", str(source), "-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive", "--format=tar", sha])
    files, switches = {}, set()
    with tarfile.open(fileobj=io.BytesIO(tar)) as t:
        for member in t:
            if member.isfile() and not member.name.startswith(LEFT_OUT):
                files[member.name] = t.extractfile(member).read()

    for path, old, new in BY_HAND:
        data = files.get(path)
        if data is None:
            sys.exit(f"by hand: {path} is not in this version")
        found = len(old.findall(data)) if isinstance(old, re.Pattern) else data.count(old)
        if not found:
            sys.exit(f"by hand: not found in {path}: {getattr(old, 'pattern', old)!r}")
        files[path] = old.sub(lambda _: new, data) if isinstance(old, re.Pattern) else data.replace(old, new)

    written, seen = 0, {}
    for path, data in files.items():
        if path in VERBATIM:
            target = VERBATIM[path]
        else:
            target = new_path(path)
            if not (path.endswith(RAW_SUFFIX) or RAW_NAMES.search(path) or path.startswith("third-party/")):
                switches.update(re.findall(rb"LARP_[A-Z0-9_]+", data))
                data = rename(path, data)
        if target in seen:
            sys.exit(f"{path} and {seen[target]} would both be {target}")
        seen[target] = path
        file = out / target
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_bytes(data)
        written += 1
    (out / "docs/upstream/IMPORT.json").write_text(json.dumps({
        "source": "https://github.com/larp-more-better/larp-more-better", "commit": sha,
        "files": written, "switches": len(switches)}, indent=2) + "\n", encoding="utf-8")
    print(f"{sha}: {written} files, {len(switches)} switches renamed -> {out}")


if __name__ == "__main__":
    main()
