#!/usr/bin/env python3
"""Makes the pictures in `assets/decals` that it has recipes for (the same
each time): the marks blades and hammers leave, pale against the shots' dark
holes.

    tools/decals.py

`slash.png` is a gash lying along the picture's x (the game turns it the way
the blade was going); `dent.png` a scuff, round about."""

import os

import numpy as np
from PIL import Image

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'assets', 'decals')
PALE = (232, 228, 216)
DUST = (176, 170, 158)


def slash():
    a = np.zeros((16, 16, 4), np.uint8)
    rng = np.random.default_rng(7)
    # A line a pixel or two thick, tapering to both ends, a little ragged.
    for x in range(1, 15):
        y = 8 + (1 if x in (4, 5, 11) else 0) - (1 if x in (8, 9) else 0)
        ends = min(x - 1, 14 - x)
        a[y, x] = (*PALE, 235 if ends > 1 else 150)
        if ends > 3:
            a[y - 1, x] = (*PALE, 170)
        if ends > 2 and rng.random() < 0.6:
            a[y + 1, x] = (*DUST, 90)
    return a


def dent():
    a = np.zeros((16, 16, 4), np.uint8)
    rng = np.random.default_rng(11)
    for y in range(16):
        for x in range(16):
            r = np.hypot(x - 7.5, y - 7.5) + rng.uniform(-0.8, 0.8)
            if r < 3.2:
                a[y, x] = (*PALE, 200)
            elif r < 5.4:
                a[y, x] = (*DUST, 120 if rng.random() < 0.8 else 0)
            elif r < 6.6 and rng.random() < 0.3:
                a[y, x] = (*DUST, 70)
    return a


for name, picture in (('slash', slash()), ('dent', dent())):
    path = os.path.normpath(os.path.join(OUT, name + '.png'))
    Image.fromarray(picture, 'RGBA').save(path)
    print(path)
