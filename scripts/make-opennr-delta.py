# SPDX-License-Identifier: GPL-3.0-or-later
"""Writes the delta that turns NVIDIA's DLSS 5 model into the openNR build of it.

    python -I scripts\\make-opennr-delta.py <NVIDIA's nvngx_dlssnr.dll> <openNR's nvngx_dlssnr.dll> <out.delta>

The engine's package brings NVIDIA's model (310.9.16.0), which only RTX 50 can use. RTX 20, 30 and 40 need the
build that openNR (https://github.com/clshortfuse/openNR, MIT) makes of that very file. The delta holds what that
build has and the model has not; the launcher puts the two together on the player's PC (`nvfiles.rs`) and takes the
result only when its SHA-256 is the one the engine accepts.

The delta is a ZIP with two entries:
  delta.json  {"format": 1, "source": {"size", "sha256"}, "target": {"size", "sha256"},
               "ops": [["c", offset in the source, length] | ["d", length], ...]}
  data.bin    the bytes of every "d", one after another
Standard library only. Reads both files whole (about 550 MB of memory).
"""
import hashlib
import json
import sys
import zipfile

BLOCK = 512  # the file alignment of a PE: what moves, moves by whole blocks


def same(a, i, b, j, most):
    """How many bytes are the same from a[i] and b[j] on, `most` at the most."""
    done, step = 0, 1 << 20
    while done < most:
        n = min(step, most - done)
        if a[i + done:i + done + n] == b[j + done:j + done + n]:
            done += n
            continue
        if n == 1:
            break
        step = max(1, n // 2)
    return done


def main(source_path, target_path, out_path):
    source, target = (memoryview(open(p, "rb").read()) for p in (source_path, target_path))
    where = {}
    for at in range(0, len(source) - BLOCK + 1, BLOCK):
        where.setdefault(hashlib.blake2b(source[at:at + BLOCK], digest_size=8).digest(), at)

    ops, data, at = [], bytearray(), 0

    def copy(offset, length):
        if ops and ops[-1][0] == "c" and ops[-1][1] + ops[-1][2] == offset:
            ops[-1][2] += length
        else:
            ops.append(["c", offset, length])

    def give(length):
        data.extend(target[at:at + length])
        if ops and ops[-1][0] == "d":
            ops[-1][1] += length
        else:
            ops.append(["d", length])

    while at < len(target):
        left = len(target) - at
        n = same(source, at, target, at, min(left, len(source) - at)) if at < len(source) else 0
        if n < 32 and left >= BLOCK:
            found = where.get(hashlib.blake2b(target[at:at + BLOCK], digest_size=8).digest())
            if found is not None:
                m = same(source, found, target, at, min(left, len(source) - found))
                if m >= BLOCK:
                    copy(found, m)
                    at += m
                    continue
        if n >= 32:
            copy(at, n)
            at += n
            continue
        # Nothing of the source here: these bytes go as they are, up to the next block.
        n = min(left, BLOCK - at % BLOCK)
        give(n)
        at += n

    # The delta makes the target, said before it is written.
    made, taken = hashlib.sha256(), 0
    for op in ops:
        if op[0] == "c":
            made.update(source[op[1]:op[1] + op[2]])
        else:
            made.update(data[taken:taken + op[1]])
            taken += op[1]
    digest = hashlib.sha256(target).hexdigest()
    if made.hexdigest() != digest or taken != len(data):
        sys.exit("The delta does not make the target")

    head = {
        "format": 1,
        "source": {"size": len(source), "sha256": hashlib.sha256(source).hexdigest()},
        "target": {"size": len(target), "sha256": digest},
        "ops": ops,
    }
    # No time and no system of its own in it: the same two files give the same delta anywhere.
    with zipfile.ZipFile(out_path, "w") as z:
        for name, content in (("delta.json", json.dumps(head, separators=(",", ":"))), ("data.bin", bytes(data))):
            entry = zipfile.ZipInfo(name, date_time=(1980, 1, 1, 0, 0, 0))
            entry.create_system = 0
            z.writestr(entry, content, compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)
    out = open(out_path, "rb").read()
    print(f"SOURCE={head['source']['sha256']} {len(source)}")
    print(f"TARGET={digest} {len(target)}")
    print(f"OPS={len(ops)} DATA={len(data)}")
    print(f"DELTA={hashlib.sha256(out).hexdigest()} {len(out)}")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit(__doc__)
    main(*sys.argv[1:])
