#!/usr/bin/env python3
"""Tiles pictures into one, each cropped the same, a row at a time:

    tools/tile.py OUT COLUMNS CROP PICTURE...

CROP is x0,y0,x1,y1 as shares of each picture (0,0,1,1 for the whole of
it). A PICTURE of `-` leaves its place empty (to start the next set on a new
row). Pictures of another size are scaled to the first's (PIL's resize fails
on some machines, so this samples them itself). A sheet wider than
MAZE_TILE_WIDTH pixels (2000 unless it says; 0 for any width) is shrunk to
fit, by a whole number, each pixel the average of those it stands for.
Prints what it wrote and how big it is."""

import os
import sys

import numpy as np
from PIL import Image

GAP = 4

if len(sys.argv) < 5:
    sys.exit(__doc__)
out, cols, box = sys.argv[1], int(sys.argv[2]), [float(v) for v in sys.argv[3].split(',')]
names = sys.argv[4:]
tiles = []
for name in names:
    if name == '-':
        tiles.append(None)
        continue
    a = np.asarray(Image.open(name).convert('RGB'))
    h, w = a.shape[:2]
    tiles.append(a[int(box[1] * h):int(box[3] * h), int(box[0] * w):int(box[2] * w)])
first = next((t for t in tiles if t is not None), None)
if first is None:
    sys.exit('no pictures')
h, w = first.shape[:2]
rows = (len(tiles) + cols - 1) // cols
sheet = np.full((rows * h + (rows - 1) * GAP, cols * w + (cols - 1) * GAP, 3), 24, np.uint8)
for k, a in enumerate(tiles):
    if a is None:
        continue
    if a.shape[:2] != (h, w):
        ys, xs = (np.arange(h) * a.shape[0] / h).astype(int), (np.arange(w) * a.shape[1] / w).astype(int)
        a = a[ys][:, xs]
    r, c = divmod(k, cols)
    y, x = r * (h + GAP), c * (w + GAP)
    sheet[y:y + h, x:x + w] = a
limit = int(os.environ.get('MAZE_TILE_WIDTH', '2000'))
by = -(-sheet.shape[1] // limit) if limit > 0 else 1
if by > 1:
    rows, cols = sheet.shape[0] // by, sheet.shape[1] // by
    sheet = sheet[:rows * by, :cols * by].reshape(rows, by, cols, by, 3).mean(axis=(1, 3)).astype(np.uint8)
Image.fromarray(sheet).save(out)
print(f'{out}: {sheet.shape[1]}x{sheet.shape[0]}')
