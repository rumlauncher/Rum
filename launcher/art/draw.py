"""Rum's own art, drawn from nothing: `python art/draw.py` in launcher/ writes assets/ (mark, word, banner, icon). Needs Pillow and NumPy."""
import math, pathlib
import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageChops

OUT = pathlib.Path(__file__).resolve().parent.parent / "assets"
CREAM, GOLD, LIGHT, COPPER, DARK, SEA, DEEP = (250, 242, 226), (240, 160, 48), (255, 205, 118), (184, 84, 22), (34, 16, 4), (16, 74, 78), (6, 24, 27)


def ramp(size, top, bottom):
    t = np.linspace(0, 1, size[1])[:, None, None]
    a = np.repeat(np.array(top)[None, None] * (1 - t) + np.array(bottom)[None, None] * t, size[0], 1)
    return Image.fromarray(a.astype("uint8"), "RGB")


def rum(size, level, wave, length, phase=0.0):
    """Rum up to `level` (a share of the height, from the top) with a wavy face: its mask, and that of the line of light on it."""
    w, h = size
    x = np.arange(w)
    y = level * h + wave * np.sin(x / length * math.tau + phase) + wave * 0.45 * np.sin(x / length * math.tau * 1.9 + phase + 1)
    rows = np.arange(h)[:, None]
    return [Image.fromarray(((m) * 255).astype("uint8"), "L") for m in (rows >= y, (rows >= y) & (rows < y + wave * 0.75))]


def poured(shape, level, wave, length, above, phase=0.0):
    """`shape` (a mask) in `above`, filled with rum from `level` down."""
    size = shape.size
    body, light = rum(size, level, wave, length, phase)
    out = Image.new("RGBA", size, (0, 0, 0, 0))
    out.paste(above, (0, 0), shape)
    out.paste(ramp(size, LIGHT, COPPER), (0, 0), ImageChops.multiply(shape, body))
    out.paste(Image.new("RGB", size, (255, 232, 176)), (0, 0), ImageChops.multiply(shape, light))
    return out


def word():
    """RUM in stout slab letters: how much of each texel they cover."""
    k = 4
    H, S, T, B = 200 * k, 58 * k, 30 * k, 13 * k  # the height, a stem, a slab's height, how far it stands out
    w = 700 * k
    m = Image.new("L", (w, H), 0)
    d = ImageDraw.Draw(m)
    def stem(x, top=True, foot=True, out=(B, B)):
        d.rectangle([x, 0, x + S, H], fill=255)
        for there, y in ((top, 0), (foot, H - T)):
            if there:
                d.rectangle([x - out[0], y, x + S + out[1], y + T], fill=255)
    # R
    x = B
    bowl = 118 * k
    d.rounded_rectangle([x + S - 40 * k, 0, x + S + 92 * k, bowl], radius=bowl // 2, fill=255)
    d.rectangle([x, 0, x + S + 30 * k, bowl], fill=255)
    d.rounded_rectangle([x + S - 4 * k, 34 * k, x + S + 42 * k, bowl - 34 * k], radius=25 * k, fill=0)
    d.rectangle([x + S, 34 * k, x + S + 18 * k, bowl - 34 * k], fill=0)
    d.polygon([(x + S - 6 * k, bowl - 12 * k), (x + S + 52 * k, bowl - 12 * k), (x + S + 104 * k, H), (x + S + 38 * k, H)], fill=255)
    d.rectangle([x + S + 34 * k, H - T, x + S + 116 * k, H], fill=255)
    stem(x)
    # U
    x = 212 * k
    inner = 50 * k
    d.rounded_rectangle([x, 20 * k, x + 2 * S + inner, H], radius=74 * k, fill=255)
    d.rounded_rectangle([x + S, -60 * k, x + S + inner, H - 50 * k], radius=25 * k, fill=0)
    d.rectangle([x, 0, x + S, H - 80 * k], fill=255)
    d.rectangle([x + S + inner, 0, x + 2 * S + inner, H - 80 * k], fill=255)
    d.rectangle([x - B, 0, x + S + 8 * k, T], fill=255)
    d.rectangle([x + S + inner - 8 * k, 0, x + 2 * S + inner + B, T], fill=255)
    # M
    x = 416 * k
    far = 180 * k
    mid = x + (far + S) / 2
    d.polygon([(x, 0), (x + 62 * k, 0), (mid, 112 * k), (x + far + S - 62 * k, 0), (x + far + S, 0), (mid + 22 * k, H - 24 * k), (mid - 22 * k, H - 24 * k)], fill=255)
    stem(x)
    stem(x + far)
    m = m.crop(m.getbbox())
    h = 240
    return m.resize((round(m.width * h / m.height), h), Image.LANCZOS)


def filled(m):
    """The name for pictures: the launcher pours the rum itself (theme.rs, `wordmark`)."""
    return poured(m, 0.52, m.height / 40, m.height * 0.75, Image.new("RGB", m.size, CREAM))


def bottle(n):
    """A stout rum bottle, half full, `n` texels high on a clear square."""
    s = 1024
    m = Image.new("L", (s, s), 0)
    d = ImageDraw.Draw(m)
    d.rounded_rectangle([212, 372, 812, 984], radius=92, fill=255)
    d.pieslice([212, 268, 812, 700], 180, 360, fill=255)
    d.rectangle([420, 150, 604, 420], fill=255)
    d.rounded_rectangle([388, 176, 636, 250], radius=26, fill=255)
    inside = m.filter(ImageFilter.MinFilter(33)).filter(ImageFilter.MinFilter(33))
    glass = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    glass.paste(Image.new("RGB", (s, s), CREAM), (0, 0), m)
    glass.paste(Image.new("RGB", (s, s), SEA), (0, 0), inside)
    body, light = rum((s, s), 0.56, 26, 520, 0.4)
    glass.paste(ramp((s, s), (255, 214, 130), COPPER), (0, 0), ImageChops.multiply(inside, body))
    glass.paste(Image.new("RGB", (s, s), (255, 236, 190)), (0, 0), ImageChops.multiply(inside, light))
    d = ImageDraw.Draw(glass)
    d.rounded_rectangle([436, 44, 588, 168], radius=26, fill=(*GOLD, 255))  # the cork
    d.rounded_rectangle([300, 700, 330, 890], radius=15, fill=(255, 240, 205, 255))  # light on the glass
    return glass.resize((n, n), Image.LANCZOS)


def icon(n):
    """The bottle on a tile of the sea's colour: for Windows."""
    s = 1024
    tile = Image.new("L", (s, s), 0)
    ImageDraw.Draw(tile).rounded_rectangle([16, 16, 1008, 1008], radius=210, fill=255)
    out = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    out.paste(ramp((s, s), (20, 92, 96), DEEP), (0, 0), tile)
    b = bottle(1080)
    out.alpha_composite(b, (0, 0), (28, 40, 1052, 1064))
    return out.resize((n, n), Image.LANCZOS)


def banner():
    """A bottle's label lying on glass: at the left rum behind a wavy edge, at the right the rings of a cask's head. Between them clear."""
    k, (w, h) = 3, (626, 167)
    W, H = w * k, h * k
    out = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    y = np.arange(H)[:, None]
    x = np.arange(W)[None]
    edge = 196 * k + 13 * k * np.sin(y / (96 * k) * math.tau) + 6 * k * np.sin(y / (47 * k) * math.tau + 1.2)
    def lay(mask, colour, a=255):
        im = Image.new("RGBA", (W, H), (*colour, 0)) if not isinstance(colour, Image.Image) else colour.convert("RGBA")
        im.putalpha(Image.fromarray((np.clip(mask, 0, 1) * a).astype("uint8"), "L"))
        out.alpha_composite(im)
    lay(x < edge + 34 * k + 6 * k * np.sin(y / (70 * k) * math.tau + 2), COPPER, 90)
    lay(x < edge + 15 * k, COPPER, 170)
    lay(x < edge, ramp((W, H), LIGHT, (224, 132, 34)))
    lay((x < edge) & (x > edge - 3 * k), (255, 236, 190))
    cx, cy = W + 6 * k, H * 0.62
    r = np.hypot(x - cx, y - cy) / k
    for a, b, colour, alpha in ((0, 44, COPPER, 90), (52, 56, GOLD, 200), (64, 104, COPPER, 70), (112, 115, GOLD, 150), (124, 158, COPPER, 45)):
        lay((r >= a) & (r < b), colour, alpha)
    for t in range(12):  # the staves
        ang = math.pi * (0.5 + t / 11)
        dist = np.abs((x - cx) * math.sin(ang) - (y - cy) * math.cos(ang)) / k
        lay((dist < 0.7) & (r > 64) & (r < 104), DEEP, 150)
    return out.resize((w, h), Image.LANCZOS)


if __name__ == "__main__":
    made = word()
    (OUT / "word.a8").write_bytes(made.tobytes())
    filled(made).save(OUT / "word.png")
    print("word", made.size)
    (OUT / "mark-128.rgba").write_bytes(bottle(128).tobytes())
    icon(512).save(OUT / "mark.png")
    icon(256).save(OUT / "mark.ico", sizes=[(n, n) for n in (16, 20, 24, 32, 40, 48, 64, 128, 256)])
    (OUT / "banner.rgba").write_bytes(banner().tobytes())
    banner().save(OUT / "banner.png")
