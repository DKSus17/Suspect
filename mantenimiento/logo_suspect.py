# SPDX-License-Identifier: GPL-3.0-or-later
"""Takes the SUSPECT mark (the S of launcher\\branding\\SUSPECT.svg) to the places that cannot read an SVG.

    python logo_suspect.py            writes launcher\\ui\\logo.png and logo-mark.png
    python logo_suspect.py --outline  prints the points of engine\\crates\\suspect-ingame-ui\\src\\logo.rs

The programs' icon, launcher\\branding\\victory-suspect.ico and its copy in engine\\crates\\suspect-gpu\\assets, is the
brand's own SUSPECT.ico, as it was given. launcher\\ui\\suspect-mark.svg is the same drawing without its margin.
"""
import sys
from pathlib import Path

from PIL import Image, ImageDraw

LAUNCHER = Path(__file__).resolve().parent.parent / "launcher"
GREEN = (0xB9, 0xF5, 0x29)
# The mark's box in the SVG, whose drawing is 1280 by 1280, and the units of logo.rs: ten of the SVG's.
LEFT, TOP, WIDE, HIGH = 100.0, 332.0, 1080.0, 616.0
UNIT = 10.0


def curve(a, b, c, d, steps):
    for i in range(1, steps + 1):
        t = i / steps
        yield tuple((1 - t) ** 3 * p + 3 * (1 - t) ** 2 * t * q + 3 * (1 - t) * t * t * r + t ** 3 * s for p, q, r, s in zip(a, b, c, d))


def half():
    """The upper half of the S, its curves as short lines; the lower one is the same turned half round."""
    return [(1180, 332), (478, 332), *curve((478, 332), (339, 332), (190, 443), (190, 571), 20), *curve((190, 571), (190, 657), (253, 718), (343, 718), 12),
            (520, 718), (696, 562), (451, 562), *curve((451, 562), (424, 562), (410, 551), (413, 534), 7), *curve((413, 534), (417, 512), (451, 488), (484, 488), 8),
            (1046, 488)]


def halves():
    upper = [(x - LEFT, y - TOP) for x, y in half()]
    return upper, [(WIDE - x, HIGH - y) for x, y in upper]


def picture(side):
    """The mark over the whole width of a square, on nothing."""
    big = 8 * side
    scale = big / WIDE
    top = (big - HIGH * scale) / 2
    mask = Image.new("L", (big, big), 0)
    draw = ImageDraw.Draw(mask)
    for points in halves():
        draw.polygon([(x * scale, top + y * scale) for x, y in points], fill=255)
    image = Image.new("RGBA", (side, side), (*GREEN, 0))
    image.putalpha(mask.resize((side, side), Image.Resampling.BOX))
    return image


def main():
    if "--outline" in sys.argv[1:]:
        points = [f"({x / UNIT:.2f}, {y / UNIT:.2f})" for x, y in halves()[0]]
        print(f"{len(points)} points, {WIDE / UNIT} by {HIGH / UNIT}")
        for i in range(0, len(points), 7):
            print("    " + ", ".join(points[i:i + 7]) + ",")
        return
    for name, side in [("logo.png", 640), ("logo-mark.png", 96)]:
        picture(side).save(LAUNCHER / "ui" / name)
        print("written", name)


if __name__ == "__main__":
    main()
