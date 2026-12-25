#!/usr/bin/env python3
"""Draws the building tools' icons (assets/icons: move, paint, mend,
blueprint), 24 pixels square, in the look of the rest: flat shapes in a few
colours, with a dark line round them.

    python3 tools/icons.py
"""

from pathlib import Path

from PIL import Image

INK = (34, 30, 38, 255)
GREY, LIGHT = (150, 152, 160, 255), (214, 216, 222, 255)
ORANGE, PALE = (240, 140, 40, 255), (250, 190, 90, 255)
BLUE, SKY = (44, 92, 168, 255), (110, 160, 226, 255)
WHITE, WOOD = (236, 242, 250, 255), (150, 110, 72, 255)


class Icon:
    def __init__(self):
        self.dots = {}

    def box(self, x, y, w, h, colour):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.dots[i, j] = colour

    def rows(self, x, y, rows, colour):
        for j, row in enumerate(rows):
            for i, c in enumerate(row):
                if c != " ":
                    self.dots[x + i, y + j] = colour

    def save(self, name):
        image = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
        for (x, y) in self.dots:
            for i, j in [(1, 0), (-1, 0), (0, 1), (0, -1)]:
                if 0 <= x + i < 24 and 0 <= y + j < 24:
                    image.putpixel((x + i, y + j), INK)
        for at, colour in self.dots.items():
            image.putpixel(at, colour)
        image.save(Path(__file__).parent.parent / "assets" / "icons" / f"{name}.png")


def bricks(icon, y, joints, colour=GREY):
    """A course of them 3 high, from x 2 to 21, parted at `joints`."""
    ends = [1, *joints, 22]
    for a, b in zip(ends, ends[1:]):
        icon.box(a + 1, y, b - a - 1, 1, LIGHT)
        icon.box(a + 1, y + 1, b - a - 1, 2, colour)


move = Icon()
move.box(8, 8, 8, 8, GREY)
move.box(8, 8, 8, 2, LIGHT)
up = ["   ##   ", "  ####  ", " ###### ", "   ##   "]
move.rows(8, 2, up, ORANGE)
move.rows(8, 18, up[::-1], ORANGE)
side = ["".join(row[k] for row in up) for k in range(8)]
move.rows(2, 8, side, ORANGE)
move.rows(18, 8, [row[::-1] for row in side], ORANGE)
move.save("move")

paint = Icon()
paint.box(3, 3, 15, 6, ORANGE)
paint.box(3, 3, 15, 2, PALE)
paint.box(18, 5, 3, 1, GREY)
paint.box(20, 6, 1, 6, GREY)
paint.box(10, 11, 11, 1, GREY)
paint.box(10, 12, 1, 2, GREY)
paint.box(9, 14, 3, 8, WOOD)
paint.save("paint")

mend = Icon()
bricks(mend, 4, [8, 15])
bricks(mend, 8, [5, 12, 18])
bricks(mend, 12, [8, 15])
bricks(mend, 16, [5, 12, 18])
mend.box(9, 8, 3, 7, INK)
mend.box(6, 8, 6, 3, ORANGE)
mend.box(6, 8, 6, 1, PALE)
mend.box(9, 12, 6, 3, ORANGE)
mend.box(9, 12, 6, 1, PALE)
mend.save("mend")

blueprint = Icon()
blueprint.box(3, 3, 18, 18, BLUE)
for k in range(6, 21, 5):
    blueprint.box(k, 3, 1, 18, (56, 106, 184, 255))
    blueprint.box(3, k, 18, 1, (56, 106, 184, 255))
blueprint.box(6, 11, 12, 7, WHITE)
blueprint.box(7, 12, 10, 5, BLUE)
for k in range(6):
    blueprint.box(6 + k, 10 - k, 1, 1, WHITE)
    blueprint.box(17 - k, 10 - k, 1, 1, WHITE)
blueprint.box(10, 14, 1, 4, WHITE)
blueprint.box(13, 14, 1, 4, WHITE)
blueprint.box(10, 14, 4, 1, WHITE)
blueprint.box(18, 3, 3, 3, SKY)
blueprint.save("blueprint")
