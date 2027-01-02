"""Draws the marks of the pages in the launcher's foot and on its page About, in RUM's colours: cream to amber, with the drink's wave in them.
Our own drawings of each service's mark, only to say where a button leads. Writes assets/links.rgba (8 of 96 x 96, side by side) and links.png."""
import math
from pathlib import Path
from PIL import Image, ImageDraw

N, S = 96, 8                       # one mark's size, and how much larger it is drawn
B = N * S
OUT = Path(__file__).resolve().parent.parent / "assets"


def sheet():
    im = Image.new("L", (B, B), 0)
    return im, ImageDraw.Draw(im)


def p(*points):
    return [(x * B / 100, y * B / 100) for x, y in points]


def box(x0, y0, x1, y1):
    return [v * B / 100 for v in (x0, y0, x1, y1)]


def curve(a, b, c, d, n=40):
    return [tuple((1 - t) ** 3 * a[i] + 3 * (1 - t) ** 2 * t * b[i] + 3 * (1 - t) * t * t * c[i] + t ** 3 * d[i] for i in (0, 1)) for t in (k / n for k in range(n + 1))]


def x():
    im, d = sheet()
    d.polygon(p((8, 10), (34, 10), (92, 90), (66, 90)), fill=255)
    d.polygon(p((22.5, 17), (30.5, 17), (77.5, 83), (69.5, 83)), fill=0)
    d.polygon(p((82, 10), (91, 10), (58.5, 47.5), (54, 41.3)), fill=255)
    d.polygon(p((9, 90), (18, 90), (46, 57.8), (41.5, 51.6)), fill=255)
    return im


def tiktok():
    im, d = sheet()
    d.ellipse(box(14, 42, 66, 94), fill=255)
    d.ellipse(box(28.5, 56.5, 51.5, 79.5), fill=0)
    d.rectangle(box(46, 36, 52, 67), fill=0)
    d.rectangle(box(51.5, 6, 66, 68), fill=255)
    arm = curve((66, 6), (67, 20), (76, 29), (90, 30)) + curve((90, 44.5), (80, 44.5), (72, 41), (66, 36.5))
    d.polygon(p(*arm), fill=255)
    return im


def youtube():
    im, d = sheet()
    d.rounded_rectangle(box(4, 19, 96, 81), radius=B * 0.19, fill=255)
    d.polygon(p((40, 35.5), (40, 64.5), (66, 50)), fill=0)
    return im


def fluxer():
    im, d = sheet()
    d.ellipse(box(6, 6, 94, 94), fill=255)
    for y in (38, 61):
        line = [(t, y - 7.5 * math.sin((t - 22) / 56 * 2 * math.pi)) for t in [22 + k * 0.5 for k in range(113)]]
        for q in line:
            d.ellipse(box(q[0] - 4.6, q[1] - 4.6, q[0] + 4.6, q[1] + 4.6), fill=0)
    return im


def discord():
    im, d = sheet()
    half = curve((50, 23), (54, 23), (58, 23.3), (62.5, 24)) + [(65, 18.5)] + curve((65, 18.5), (72, 19.8), (78, 22), (83.5, 24.6))
    half += curve((83.5, 24.6), (93, 39), (98, 54), (96, 74)) + curve((96, 74), (89, 79.5), (81.5, 82.5), (74, 84)) + [(68.3, 75.2)]
    half += curve((68.3, 75.2), (62, 77.6), (56, 78.4), (50, 78.4))
    d.polygon(p(*half, *[(100 - a, b) for a, b in reversed(half)]), fill=255)
    for cx in (33.5, 66.5):
        d.ellipse(box(cx - 8.2, 44, cx + 8.2, 62), fill=0)
    return im


def recomplauncher():
    im, d = sheet()
    d.rectangle(box(14, 12, 67, 27), fill=255)
    d.pieslice(box(44, 12, 88, 58), -90, 90, fill=255)
    d.pieslice(box(54, 27, 74, 44), -90, 90, fill=0)
    d.rectangle(box(44, 27, 64, 43.5), fill=0)
    d.rectangle(box(40, 43.5, 66, 58), fill=255)
    d.polygon(p((50, 56), (69, 56), (91, 89), (72, 89)), fill=255)
    d.rectangle(box(20, 37, 34, 72), fill=255)
    d.polygon(p((8, 68), (46, 68), (27, 91)), fill=255)
    return im


def github():
    im, d = sheet()
    d.ellipse(box(5, 5, 95, 95), fill=255)
    # The cat: ears and head, its body down to the edge, and the tail at the left.
    half = curve((50, 30), (55, 30), (59, 30.6), (63, 31.8)) + curve((63, 31.8), (68, 28), (72, 26.4), (75.5, 26.2)) + curve((75.5, 26.2), (77.6, 31), (77.6, 36), (76.2, 39.5))
    half += curve((76.2, 39.5), (80.5, 44), (82, 49), (81.5, 55)) + curve((81.5, 55), (80.5, 67), (72, 72), (61, 73.2)) + curve((61, 73.2), (64, 76), (65, 79), (65, 83)) + [(65, 100)]
    d.polygon(p(*half, *[(100 - a, b) for a, b in reversed(half)]), fill=0)
    tail = curve((20, 69), (29, 69.5), (29, 82.5), (40, 81)) + curve((40, 88), (26, 90), (26, 77), (20, 69))
    d.polygon(p(*tail), fill=0)
    # (What of the disc is left under it stays round.)
    rim = Image.new("L", (B, B), 0)
    ImageDraw.Draw(rim).ellipse(box(5, 5, 95, 95), fill=255)
    return Image.composite(im, Image.new("L", (B, B), 0), rim)


def kofi():
    im, d = sheet()
    d.rounded_rectangle(box(62, 30, 97, 64), radius=B * 0.16, fill=255)
    d.rounded_rectangle(box(70, 39.5, 87.5, 54.5), radius=B * 0.07, fill=0)
    d.rounded_rectangle(box(4, 22, 76, 82), radius=B * 0.17, fill=255)
    d.rectangle(box(4, 22, 76, 50), fill=255)
    heart = [(40 + 1.12 * 16 * math.sin(t) ** 3, 48 - 1.12 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))) for t in [k * math.pi / 90 for k in range(180)]]
    d.polygon(p(*heart), fill=0)
    return im


def drink():
    """Cream over amber, and the darker drink from a wave down."""
    m = 4 * N
    im = Image.new("RGB", (m, m))
    px = im.load()
    for x_ in range(m):
        wave = 0.645 + 0.047 * math.sin(x_ / m * 2 * math.pi * 1.15 + 0.5)
        for y in range(m):
            t = y / m
            if t < wave:
                top, low, k = (255, 242, 214), (250, 190, 92), t / 0.66
            else:
                top, low, k = (240, 150, 44), (206, 100, 28), (t - wave) / (1 - wave)
            px[x_, y] = tuple(round(a + (b - a) * min(k, 1)) for a, b in zip(top, low))
    return im.resize((N, N), Image.LANCZOS)


if __name__ == "__main__":
    # (In the order of launcher.rs's LINKS.)
    marks = [x(), tiktok(), youtube(), fluxer(), discord(), recomplauncher(), github(), kofi()]
    all_ = Image.new("RGBA", (N * len(marks), N))
    for n, mark in enumerate(marks):
        one = drink().convert("RGBA")
        one.putalpha(mark.resize((N, N), Image.LANCZOS))
        all_.paste(one, (n * N, 0))
    (OUT / "links.rgba").write_bytes(all_.tobytes())
    all_.save(OUT / "links.png", optimize=True)
