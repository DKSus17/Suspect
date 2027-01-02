# SPDX-License-Identifier: GPL-3.0-or-later
"""Gives what Suspect Native is made of our name: its crates, files, libraries, folders, logs and texts.

    python -I native/names.py <checkout, with identity.patch and switches.py on it>

It is run after switches.py, and what it leaves is committed: a rule and not a patch, so that another version of Darner
needs little new. The name stays where it says whose work this is: in NOTICE.md and every other paper (*.md, LICENSE*,
COPYING), in the comments of the code, in addresses, and in the copyright and the credits that the program shows. And in one word that others
read: `darner.exe`, the host that mods written for Darner look for while they load (`mods/host_name.rs`).
"""
import pathlib
import re
import subprocess
import sys

# (And bcpack.rs, by whose bytes the textures kept on the player's PC are known: switches.py, MARK.)
PAPERS = re.compile(r"(\.md|/bcpack/bcpack\.rs|(^|/)(LICENSE|COPYING|NOTICE)[^/]*|\.git-blame-ignore-revs)$", re.I)
# What stays as it is, wherever it is.
KEPT = [
    re.compile(rb"(?:https?://|git\.gtahub\.st/|github\.com/|radicle\.)[^\s\"'`)>]*"),
    re.compile(rb'(?<=const DARNERS: &str = )"darner\.exe"'),
    re.compile(rb'\("LegalCopyright", "[^"]*"\)'),
    re.compile(rb"const ABOUT_CREDITS: &str = [^\n]*"),
    re.compile(rb'row\("Project", [^\n]*'),
]
# Names that are not made by the rule below: the first that fits.
OURS = [
    (rb'name\[\.\.13\], shot\.formats\), \(&b"Darner_1', b'name[..14], shot.formats), (&b"Suspect_1'),  # (a letter more, in a test)
    (rb'"L/darner/mods"', b'"L/suspect-native/mods"'),  # (two tests: its folder where no launcher names one, and what the page may not say)
    (rb'!text\.to_lowercase\(\)\.contains\("darner"\) && ', b""),
    (rb'" Darner "', b'" Suspect "'),  # (a value as a player may write it, in a test)
    (rb"this program as \{DARNERS\} in the folder", b"this program in the folder"),  # (in the log)
    (rb"`darner\.exe` \(\[`DARNERS`\]\)", b"the one of [`SUSPECTS`]"),
    (rb"darner dstorage\\0", b"suspect-dstore\\0\\0"),  # (sixteen bytes)
    (rb'\[\.\.6\]\.copy_from_slice\(b"darner"\)', rb'[..7].copy_from_slice(b"suspect")'),
    (rb"darner-native", rb"suspect-native-maker"),  # (the program that makes the game's, whose name is suspect-native.exe)
    (rb"darner_native", rb"suspect_native"),
    (rb"darner\.exe", rb"suspect-native.exe"),
    (rb"(?<![\w.-])darner(?= (?:get-|native|run|config|clear))", rb"suspect-native"),
    (rb'(?<=join\(")darner(?="\))', rb"suspect-native"),
    (rb"(?i)(?<=AppData[\\/]Local[\\/])darner(?![\w-])", rb"suspect-native"),
    (rb'(?m)^name = "darner"', rb'name = "suspect-native"'),
    (rb"(?<=-p )darner(?![\w-])", rb"suspect-native"),
    (rb"CARGO_BIN_EXE_darner(?![\w-])", rb"CARGO_BIN_EXE_suspect-native"),
    (rb"DARNER_", rb"SUSPECT_NATIVE_"),  # (the shaders' own macros and what is given to them)
    (rb"darner", rb"suspect"),
    (rb"DARNER", rb"SUSPECT"),
]
# Said twice on the page of the credits: ABOUT_CREDITS, below these rows, has it with its authors and the licence.
TWICE = {
    "native/crates/darner-pc/src/panels/f1/studio.rs": b'            row("Based on", "Darner, git.gtahub.st/trustno1/darner"),\n',
    "native/crates/darner-pc/src/panels/words.rs": '    ("Based on", "", "Basado en"),\n'.encode(),
}
# The paragraph of the credits in F1: the licence, what is ours, and then everybody whose work it is made of.
CREDITS = ("native/crates/darner-pc/src/panels/f1/studio.rs", re.compile(rb'const ABOUT_CREDITS: &str = "[^"\n]*";'), (
    'const ABOUT_CREDITS: &str = "SUSPECT NATIVE is free software under the GNU GPL version 3, with no warranty. Its name, icon, colours and texts are '
    "the Suspect project's. Credits: Hustler by CoinTosser; worldsmith by worldsmithh (the trainer); Darner v2026.12.25.01 by TrustNo1 and its contributors "
    "(git.gtahub.st/TrustNo1/Darner), of which this is a version modified by us on 2026-12-26 and 2026-12-27 that they do not endorse; and everyone in "
    'NOTICE.md and CREDITS.md, which come with every release.";').encode())
# What our own notice, at the head of NOTICE.md, says of it.
NOTICE = [
    ("the names of its switches, `SUSPECT_NATIVE_` and the rest where Darner's are `DARNER_*`;", "the names of its switches, `SUSPECT_NATIVE_` and the rest where Darner's are `DARNER_*`, and of its crates, libraries, files and folders, `suspect` and the rest where Darner's are `darner` (what is below names them as Darner does);"),
    ("no question to Darner's site about new versions;", "no question to Darner's site about new versions; the vibration of Xbox pads as Darner put it right in v2026.12.26.01 (`native/vibration.patch` in Suspect's repository);"),
    ("with `SUSPECT_NATIVE_MODS_DIR` set, those in `%LOCALAPPDATA%\\darner\\mods` are not loaded.", "nothing is read from or written to the folder of a Darner of the player's own (`%LOCALAPPDATA%\\darner`)."),
]
RULE = re.compile(b"|".join(b"(?P<k%d>%s)" % (i, k.pattern) for i, k in enumerate(KEPT)) + b"|" + b"|".join(b"(?P<o%d>%s)" % (i, o.replace(b"(?m)", b"").replace(b"(?i)", b"")) for i, (o, _) in enumerate(OURS)), re.M)
OF_LOCAL = re.compile(rb"(?i)(AppData[\\/]Local[\\/])darner(?![\w-])")


def told(match):
    group = match.lastgroup
    if group.startswith("k"):
        return match[0]
    return OURS[int(group[1:])][1]


def spoken(line):
    """`Darner` in a line of Rust: our name in what it says and in what it calls so, not in its comments."""
    kept = [m.span() for k in KEPT for m in k.finditer(line)]
    out, at, quoted, raw = [], 0, False, False
    while at < len(line):
        inside = next((e for s, e in kept if s <= at < e), None)
        if inside:
            out.append(line[at:inside])
            quoted ^= out[-1].count(b'"') % 2 == 1
            at = inside
            continue
        if not quoted and line.startswith(b"//", at):
            break
        c = line[at:at + 1]
        if c == b"\\" and quoted and not raw:
            out.append(line[at:at + 2])
            at += 2
            continue
        if c == b'"' and line[at - 1:at + 2] != b"'\"'":
            quoted = not quoted
            raw = quoted and re.search(rb"\bb?r#*$", line[:at]) is not None
        if line.startswith(b"Darner", at) and not re.match(rb"\w", line[at - 1:at] or b" "):
            name = quoted and not re.match(rb"[\w\\/.-]", line[at + 6:at + 7]) and line[at - 1:at] not in (b"\\", b"/")
            out.append(b"Suspect Native" if name else b"Suspect")
            at += 6
            continue
        out.append(c)
        at += 1
    return b"".join(out) + line[at:]


def main(root):
    root = pathlib.Path(root)
    git = lambda *a: subprocess.run(["git", "-C", str(root), *a], capture_output=True, check=True).stdout.decode()
    names = [n for n in git("grep", "-l", "-I", "-i", "-z", "darner").split("\0") if n and not PAPERS.search(n)]
    names += [n for n in TWICE if n not in names]
    for name in names:
        path = root / name
        data = path.read_bytes()
        if name in TWICE:
            gone = TWICE[name] if b"\r\n" not in data else TWICE[name].replace(b"\n", b"\r\n")
            if data.count(gone) != 1:
                sys.exit(f"{name}: the row of the credits is not there once")
            data = data.replace(gone, b"")
            path.write_bytes(data)
        if name == CREDITS[0]:
            data, once = CREDITS[1].subn(lambda _: CREDITS[2], data)
            if once != 1:
                sys.exit(f"{name}: the paragraph of the credits is not there once")
            path.write_bytes(data)
        new = RULE.sub(told, OF_LOCAL.sub(rb"\1suspect-native", data))
        if name.endswith(".rs"):
            new = b"\n".join(spoken(line) for line in new.split(b"\n"))
        elif name.endswith((".bat", ".yml", ".ps1", ".ini", ".txt")):
            new = b"\n".join(line if re.match(rb"\s*(#|;|rem |::)", line, re.I) or any(k.search(line) for k in KEPT) else re.sub(rb"\bDarner\b", b"Suspect Native", line) for line in new.split(b"\n"))
        if new != data:
            path.write_bytes(new)
    # The files and folders. (`git add -A` tells what moved.)
    moved = 0
    for name in [n for n in git("ls-files", "-z").split("\0") if "darner" in n.lower()]:
        to = root / "/".join(RULE.sub(told, part.encode()).decode() for part in name.split("/"))
        to.parent.mkdir(parents=True, exist_ok=True)
        (root / name).replace(to)
        moved += 1
    for left in sorted((p for p in root.rglob("*darner*") if p.is_dir() and "target" not in p.parts), key=lambda p: -len(p.parts)):
        for empty in sorted((p for p in left.rglob("*") if p.is_dir()), key=lambda p: -len(p.parts)):
            empty.rmdir()
        left.rmdir()
    notice = root / "NOTICE.md"
    text = notice.read_bytes().decode()
    for old, new in NOTICE:
        if text.count(old) != 1:
            sys.exit(f"NOTICE.md: {old} is not there once")
        text = text.replace(old, new)
    notice.write_bytes(text.encode())
    print(f"{len(names)} files with the name, {moved} moved")


if __name__ == "__main__":
    main(*sys.argv[1:])
