# The stalker's pictures (assets/entities/stalker_*.png): a walker's head and
# arms on a spider's legs, in the enemies' red, as the others are drawn.
import sys
from PIL import Image, ImageDraw
RED = (226, 64, 70, 255)
def frame(kind):
    im = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    hurt = kind == "hurt"
    step = 1 if kind == "2" else 0
    hx, hy = (17, 1) if hurt else (16, 0)
    # Legs: hip, knee (up and out), foot; one pair lifted on the second step.
    legs = [((13, 19), (5, 13), (1, 30)), ((19, 19), (27, 13), (30, 30)),
            ((13, 20), (8, 17), (6, 30)), ((19, 20), (24, 17), (25, 30)),
            ((14, 21), (11, 22), (11, 30)), ((18, 21), (21, 22), (20, 30))]
    for k, (hip, knee, foot) in enumerate(legs):
        lift = (k + step) % 2 == 0 and kind != "1"
        if hurt:
            knee = (knee[0] + (2 if k % 2 else -2), knee[1] + 3)
            foot = (foot[0] + (3 if k % 2 else -3), foot[1])
        elif lift:
            foot = (foot[0] + (1 if k % 2 else -1), foot[1] - 3)
            knee = (knee[0], knee[1] - 1)
        d.line([hip, knee], fill=RED, width=2)
        d.line([knee, foot], fill=RED, width=2)
    # Abdomen, waist, shoulders.
    d.ellipse([11, 16, 21, 23], fill=RED)
    d.rectangle([14, 11 + hy, 17, 17], fill=RED)
    d.rectangle([11, 10 + hy, 20, 12 + hy], fill=RED)
    # Arms: down by its sides, or thrown up.
    if hurt:
        d.line([(11, 11), (8, 6), (7, 1)], fill=RED, width=2)
        d.line([(20, 12), (25, 8), (27, 3)], fill=RED, width=2)
    else:
        b = step
        d.line([(11, 11), (8, 14 + b), (9, 18 + b)], fill=RED, width=2)
        d.line([(20, 11), (23, 14 - b), (23, 18 - b)], fill=RED, width=2)
    # Head, its stalk on top, its eyes.
    d.ellipse([hx - 5, hy + 1, hx + 4, hy + 9], fill=RED)
    d.line([(hx, hy), (hx, hy + 1)], fill=RED)
    for ex in (hx - 3, hx + 1):
        d.rectangle([ex, hy + 4, ex + 1, hy + 5], fill=(0, 0, 0, 0))
    return im
for kind in ("1", "2", "hurt"):
    frame(kind).save(f"{sys.argv[1]}/stalker_{kind}.png")
