# SPDX-License-Identifier: GPL-3.0-or-later
"""Gives Suspect Native's switches our name: DARNER_X is SUSPECT_NATIVE_X in every text of a checkout of Darner.

    python -I native/switches.py <checkout, with identity.patch on it>

It is run after `git am identity.patch`, and what it leaves is committed: a rule and not a patch, so that another
version of Darner needs nothing new. SUSPECT_NATIVE_ and not SUSPECT_, whose names are Suspect Classic's and the
launcher's (SUSPECT_HOME). The shaders stay as they are: what they name so are their own macros, and their text decides
whether what is compiled of them is made again. So the macros they are compiled with (-DDARNER_X) stay too. And
NOTICE.md keeps `DARNER_*`, where it speaks of Darner's own.
"""
import pathlib
import subprocess
import sys

OLD, NEW = b"DARNER_", b"SUSPECT_NATIVE_"
SHADERS = (".hlsl", ".hlsli", ".tabled")
# Its bytes are part of the mark of the textures kept on the player's PC (IDENTITY): changed, they would all be made again.
MARK = "/bcpack/bcpack.rs"
MACRO, MACRO_ASIDE = b"-DDARNER_", b"-D\0"
KEPT, ASIDE = b"`DARNER_*`", b"`\0"
# A length written as a number, of the name before.
LENGTHS = {"crates/darner-hle/src/settings.rs": (b'key.len() > 7 && key.starts_with("DARNER_")', b'key.len() > 15 && key.starts_with("DARNER_")')}


def main(root):
    root = pathlib.Path(root)
    listed = subprocess.run(["git", "-C", str(root), "grep", "-l", "-I", "-z", OLD.decode()], capture_output=True, check=True)
    names = [n for n in listed.stdout.decode().split("\0") if n and not n.endswith((*SHADERS, MARK))]
    changed = 0
    for name in names:
        path = root / name
        data = path.read_bytes()
        if name in LENGTHS:
            old, new = LENGTHS[name]
            if data.count(old) != 1:
                sys.exit(f"{name}: {old.decode()} is not there once")
            data = data.replace(old, new)
        data = data.replace(MACRO, MACRO_ASIDE)
        if name == "NOTICE.md":
            data = data.replace(KEPT, ASIDE)
        changed += data.count(OLD)
        path.write_bytes(data.replace(OLD, NEW).replace(ASIDE, KEPT).replace(MACRO_ASIDE, MACRO))
    print(f"{changed} names in {len(names)} files")


if __name__ == "__main__":
    main(*sys.argv[1:])
