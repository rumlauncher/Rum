"""Draws the cup of the achievement notice (crates/hustler-pc/assets/trophy.rgba: 96 x 96, red, green, blue, alpha). Needs Pillow."""
import math
import sys
from PIL import Image, ImageChops, ImageDraw, ImageFilter

S = 8  # drawn so much larger
N = 96 * S
mask = lambda: Image.new("L", (N, N), 0)
s = lambda *v: [n * S for n in v]


def ramp(stops, down=False):
    """Colours from the left to the right (or down), one per stop (place 0..96, colour)."""
    line = Image.new("RGB", (N, 1))
    for x in range(N):
        at = x / S
        for (a, one), (b, two) in zip(stops, stops[1:]):
            if a <= at <= b:
                line.putpixel((x, 0), tuple(round(p + (q - p) * (at - a) / (b - a)) for p, q in zip(one, two)))
                break
    return line.rotate(90, expand=True).transpose(Image.FLIP_TOP_BOTTOM).resize((N, N)) if down else line.resize((N, N))


GOLD = ramp([(0, (150, 78, 16)), (26, (190, 104, 22)), (38, (255, 214, 120)), (46, (255, 236, 172)), (58, (242, 160, 44)), (74, (170, 88, 16)), (96, (130, 62, 10))])
DARK = ramp([(0, (96, 46, 8)), (40, (196, 112, 30)), (52, (214, 130, 40)), (96, (92, 42, 6))])
BASE = ramp([(0, (10, 40, 44)), (34, (24, 92, 98)), (48, (44, 128, 132)), (66, (18, 72, 78)), (96, (8, 34, 38))])

out = Image.new("RGBA", (N, N))


def put(shape, colours):
    out.paste(colours, (0, 0), shape)


# The handles.
m = mask()
d = ImageDraw.Draw(m)
for left in (8, 58):
    d.ellipse(s(left, 15, left + 30, 47), fill=255)
for left in (14, 64):
    d.ellipse(s(left, 21, left + 18, 41), fill=0)
put(m, DARK)

# The bowl: straight above, round below.
bowl = mask()
d = ImageDraw.Draw(bowl)
d.rectangle(s(24, 13, 72, 30), fill=255)
d.pieslice(s(24, -2, 72, 60), 0, 180, fill=255)
put(bowl, GOLD)
# Darker towards its foot.
shade = ramp([(0, (0,) * 3), (28, (0,) * 3), (62, (150,) * 3), (96, (150,) * 3)], down=True).convert("L")
put(ImageChops.multiply(bowl, shade), DARK)

# The stem, and the foot it stands on.
m = mask()
d = ImageDraw.Draw(m)
d.polygon(s(43, 58, 53, 58, 51, 66, 58, 74, 38, 74, 45, 66), fill=255)
d.rounded_rectangle(s(40, 58, 56, 62), 2 * S, fill=255)
put(m, GOLD)
m = mask()
ImageDraw.Draw(m).rounded_rectangle(s(27, 74, 69, 89), 3 * S, fill=255)
put(m, BASE)
m = mask()
ImageDraw.Draw(m).rounded_rectangle(s(38, 78, 58, 84), 1 * S, fill=255)
put(m, GOLD)

# The rim, with a light line above.
m = mask()
ImageDraw.Draw(m).rounded_rectangle(s(20, 8, 76, 16), 4 * S, fill=255)
put(m, GOLD)
m = mask()
ImageDraw.Draw(m).rounded_rectangle(s(25, 9.5, 71, 11), S, fill=150)
put(m, Image.new("RGB", (N, N), (255, 250, 226)))

# A star on the bowl.
star = lambda r: [(N / 2 + r * S * (1 if i % 2 == 0 else 0.42) * math.sin(i * math.pi / 5), 33 * S - r * S * (1 if i % 2 == 0 else 0.42) * math.cos(i * math.pi / 5)) for i in range(10)]
m = mask()
ImageDraw.Draw(m).polygon(star(13), fill=255)
put(m, Image.new("RGB", (N, N), (124, 58, 8)))
m = mask()
ImageDraw.Draw(m).polygon(star(10.5), fill=255)
put(m, Image.new("RGB", (N, N), (255, 246, 214)))

# Light along the bowl's left.
m = mask()
ImageDraw.Draw(m).rounded_rectangle(s(29, 19, 32, 40), 1.5 * S, fill=170)
put(ImageChops.multiply(m.filter(ImageFilter.GaussianBlur(S / 2)), bowl), Image.new("RGB", (N, N), (255, 255, 244)))

# (Alpha weighs the colours while it is made smaller.)
small = out.convert("RGBa").resize((96, 96), Image.BOX).convert("RGBA")
open(sys.argv[1], "wb").write(small.tobytes())
if len(sys.argv) > 2:
    ground = Image.new("RGBA", (96, 96), (10, 14, 16, 255))
    ground.alpha_composite(small)
    ground.resize((576, 576), Image.LANCZOS).save(sys.argv[2])
