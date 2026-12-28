#!/usr/bin/env python3
"""Draws the built-in embellishments: every picture in assets/Gallery/Images/Embellishments.

Each picture is described here as shapes and colours (SVG), drawn by `rsvg-convert` and written as an RGBA PNG by
ImageMagick. Nothing is read from anywhere else: no fonts, no photos, no other artwork.

    python3 tools/make_embellishments.py            # all of them, and each set's icon
    python3 tools/make_embellishments.py "Bow Red"  # only these pictures, and the icons

One picture pixel is one page pixel, and a page has 200 to the inch. No picture has a drop shadow around it: a
picture's Shadow setting in the app adds one.
"""

import base64
import math
import random
import subprocess
import sys
import tempfile
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets/Gallery/Images/Embellishments"

CORAL, MUSTARD, TEAL, NAVY = "#e4695e", "#e9b44c", "#3c8d8a", "#2f4858"
BLUSH, SAGE, CREAM, KRAFT = "#f3b9b1", "#8fae8b", "#fbf3e4", "#c59e6e"
BERRY, SKY, WHITE = "#a63d5b", "#8cc3d9", "#ffffff"

TAPE, RIBBONS = "Tape & Fasteners", "Ribbons & Tags"
STICKERS, BOTANICALS = "Hearts & Stickers", "Botanicals & Frames"

PICTURES = []  # (set, name, function)


def picture(folder, name, *args):
    def add(function):
        PICTURES.append((folder, name, lambda: function(*args)))
        return function

    return add


# ---- colours and small shapes ----


def rgb(colour):
    return [int(colour[i : i + 2], 16) for i in (1, 3, 5)]


def mix(a, b, t):
    return "#" + "".join(f"{round(x + (y - x) * t):02x}" for x, y in zip(rgb(a), rgb(b)))


def dark(colour, t=0.3):
    return mix(colour, "#1c1420", t)


def light(colour, t=0.3):
    return mix(colour, WHITE, t)


def path(d, fill="none", **attrs):
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<path d="{d}" fill="{fill}"{extra}/>'


def rect(x, y, w, h, fill, r=0, **attrs):
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{fill}"{extra}/>'


def circle(x, y, r, fill, **attrs):
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{r}" fill="{fill}"{extra}/>'


def ellipse(x, y, rx, ry, fill, **attrs):
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f'<ellipse cx="{x:.2f}" cy="{y:.2f}" rx="{rx}" ry="{ry}" fill="{fill}"{extra}/>'


def group(body, **attrs):
    extra = "".join(f' {k.replace("_", "-")}="{v}"' for k, v in attrs.items())
    return f"<g{extra}>{body}</g>"


def turned(body, angle, x=0, y=0, scale=1):
    return group(body, transform=f"translate({x:.2f} {y:.2f}) rotate({angle:.2f}) scale({scale})")


def polygon(points):
    return "M" + "L".join(f"{x:.2f},{y:.2f}" for x, y in points) + "Z"


def stitches(d, colour, width=4, dash="15 9"):
    """A line of thread: each stitch has a dark line under it and a light one on it."""
    line = dict(stroke_dasharray=dash, stroke_linecap="round", stroke_linejoin="round")
    return (
        group(path(d, stroke="#2a1c14", stroke_opacity=0.35, stroke_width=width + 1, **line),
              transform="translate(1.5 2)")
        + path(d, stroke=colour, stroke_width=width, **line)
        + path(d, stroke=WHITE, stroke_opacity=0.35, stroke_width=width * 0.35, **line)
    )


class Art:
    """One picture being drawn."""

    def __init__(self, width, height):
        self.width, self.height = width, height
        self.defs, self.body, self.next = [], [], 0

    def add(self, *parts):
        self.body.extend(parts)

    def define(self, tag, attrs, inner):
        self.next += 1
        name = f"d{self.next}"
        self.defs.append(f'<{tag} id="{name}" {attrs}>{inner}</{tag}>')
        return name

    def stops(self, stops):
        return "".join(
            f'<stop offset="{at}" stop-color="{c}" stop-opacity="{o[0] if o else 1}"/>'
            for at, c, *o in stops
        )

    def linear(self, x1, y1, x2, y2, *stops):
        at = f'gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"'
        return f"url(#{self.define('linearGradient', at, self.stops(stops))})"

    def radial(self, x, y, r, *stops):
        at = f'gradientUnits="userSpaceOnUse" cx="{x}" cy="{y}" r="{r}"'
        return f"url(#{self.define('radialGradient', at, self.stops(stops))})"

    def pattern(self, w, h, body, angle=0):
        at = f'patternUnits="userSpaceOnUse" width="{w}" height="{h}" patternTransform="rotate({angle})"'
        return f"url(#{self.define('pattern', at, body)})"

    def clip(self, d, rule="nonzero"):
        return f"url(#{self.define('clipPath', '', path(d, WHITE, clip_rule=rule))})"

    def filter(self, inner):
        at = 'x="-5%" y="-5%" width="110%" height="110%" color-interpolation-filters="sRGB"'
        return f"url(#{self.define('filter', at, inner)})"

    def grain(self, amount=0.5, fx=0.6, fy=None, seed=3):
        """Paper or cloth tooth: light and dark specks, inside the shape only."""
        rows = "0 0 0 0 {0} 0 0 0 0 {0} 0 0 0 0 {0} {1} 0 0 0 {2}"
        return self.filter(
            f'<feTurbulence type="fractalNoise" baseFrequency="{fx} {fy or fx}" numOctaves="3" seed="{seed}" result="n"/>'
            f'<feColorMatrix in="n" values="{rows.format(0.1, amount, -amount * 0.5)}" result="k"/>'
            f'<feColorMatrix in="n" values="{rows.format(1, -amount, amount * 0.5)}" result="w"/>'
            '<feMerge result="m"><feMergeNode in="k"/><feMergeNode in="w"/></feMerge>'
            '<feComposite in="m" in2="SourceAlpha" operator="in" result="t"/>'
            '<feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="t"/></feMerge>'
        )

    def puffy(self, soft=8, height=5, shine=0.35):
        """Rounded edges, lit from the top left."""
        lamp = '<feDistantLight azimuth="235" elevation="52"/>'
        return self.filter(
            f'<feGaussianBlur in="SourceAlpha" stdDeviation="{soft}" result="b"/>'
            f'<feDiffuseLighting in="b" surfaceScale="{height}" diffuseConstant="1" lighting-color="#fff" result="l">{lamp}</feDiffuseLighting>'
            '<feComposite in="SourceGraphic" in2="l" operator="arithmetic" k1="1.27" result="c"/>'
            f'<feSpecularLighting in="b" surfaceScale="{height}" specularConstant="0.9" specularExponent="28" lighting-color="#fff" result="s">{lamp}</feSpecularLighting>'
            '<feComposite in="s" in2="SourceAlpha" operator="in" result="si"/>'
            f'<feComposite in="c" in2="si" operator="arithmetic" k2="1" k3="{shine}"/>'
        )

    def svg(self):
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
            f'width="{self.width}" height="{self.height}" viewBox="0 0 {self.width} {self.height}">'
            f"<defs>{''.join(self.defs)}</defs>{''.join(self.body)}</svg>"
        )


# ---- tape and fasteners ----


def torn_strip(w, h, seed, tooth=9):
    """A strip of tape with a cutter's saw edge at both ends."""
    rng = random.Random(seed)
    steps = 14
    right = [(w - 6 - (tooth if i % 2 else 0) - rng.random() * 2, 6 + (h - 12) * i / steps) for i in range(steps + 1)]
    left = [(6 + (tooth if i % 2 else 0) + rng.random() * 2, h - 6 - (h - 12) * i / steps) for i in range(steps + 1)]
    return polygon(right + left)


def tape(w, h, base, print_, seed, opacity=0.9, grain=0.5):
    art = Art(w, h)
    d = torn_strip(w, h, seed)
    sheen = art.linear(0, 0, 0, h, (0, WHITE, 0.28), (0.2, WHITE, 0.05), (0.8, "#000000", 0), (1, "#000000", 0.12))
    body = path(d, base) + "".join(path(d, art.pattern(*p)) for p in print_) + path(d, sheen)
    art.add(group(group(body, filter=art.grain(grain, 0.02, 0.5, seed)), opacity=opacity))
    return art


@picture(TAPE, "Washi Tape Stripes")
def washi_stripes():
    bars = rect(0, 0, 22, 60, CREAM) + rect(30, 0, 5, 60, MUSTARD)
    return tape(1000, 150, CORAL, [(52, 60, bars, 35)], 1)


@picture(TAPE, "Washi Tape Dots")
def washi_dots():
    dots = circle(15, 15, 9, WHITE) + circle(45, 45, 9, WHITE)
    return tape(1000, 150, TEAL, [(60, 60, dots)], 2)


@picture(TAPE, "Washi Tape Gingham")
def washi_gingham():
    check = rect(0, 0, 23, 46, MUSTARD, opacity=0.6) + rect(0, 0, 46, 23, MUSTARD, opacity=0.6)
    return tape(1000, 150, "#fff8e8", [(46, 46, check)], 3)


@picture(TAPE, "Washi Tape Chevron")
def washi_chevron():
    zig = path("M-5,29 L30,4 L65,29", stroke=NAVY, stroke_width=11) + path("M-5,48 L30,23 L65,48", stroke=BLUSH, stroke_width=7)
    return tape(1000, 150, CREAM, [(60, 46, zig)], 4)


@picture(TAPE, "Washi Tape Hearts")
def washi_hearts():
    small = turned(path(HEART, BERRY), 0, 30, 32, 0.12) + turned(path(HEART, CORAL), 0, 90, 32, 0.12)
    return tape(1000, 150, BLUSH, [(120, 75, small)], 5)


@picture(TAPE, "Masking Tape")
def masking():
    art = tape(800, 170, "#ecd9a8", [], 6, 0.93, 0.9)
    rng = random.Random(6)
    for _ in range(26):  # crepe wrinkles
        x = rng.uniform(40, 760)
        y = rng.uniform(12, 70)
        end = y + rng.uniform(30, 85)
        bend = x + rng.uniform(-7, 7)
        art.add(path(f"M{x:.1f},{y:.1f} Q{bend:.1f},{(y + end) / 2:.1f} {x + 2:.1f},{end:.1f}", stroke="#a98a4c",
                     stroke_opacity=0.28, stroke_width=1.6, stroke_linecap="round"))
    return art


@picture(TAPE, "Clear Tape")
def clear_tape():
    art = Art(620, 180)
    d = torn_strip(620, 180, 7, 7)
    shine = art.linear(0, 0, 620, 180, (0, WHITE, 0.15), (0.3, WHITE, 0.62), (0.42, WHITE, 0.18), (0.7, WHITE, 0.5), (1, WHITE, 0.12))
    art.add(path(d, "#e9e4d2", fill_opacity=0.42), path(d, shine),
            path(d, stroke="#b9b29a", stroke_opacity=0.6, stroke_width=2))
    return art


def photo_corner(colour, trim):
    art = Art(260, 260)
    d = "M10,10 H250 L10,250 Z"
    fold = art.linear(10, 10, 130, 130, (0, light(colour, 0.22)), (0.75, colour), (1, dark(colour, 0.22)))
    art.add(group(path(d, fold, stroke_linejoin="round"), filter=art.grain(0.45)))
    art.add(path("M250,10 L10,250", stroke=dark(colour, 0.45), stroke_width=3))
    art.add(path("M10,10 H250 M10,10 V250", stroke=light(colour, 0.5), stroke_opacity=0.7, stroke_width=3))
    art.add(trim(colour))
    return art


picture(TAPE, "Photo Corner Kraft", KRAFT, lambda c: stitches("M30,30 H188 L30,188 Z", CREAM, 4))(photo_corner)
picture(TAPE, "Photo Corner Black", "#33302f",
        lambda c: path("M28,28 H198 L28,198 Z", stroke="#d8b46a", stroke_width=3)
        + path("M40,40 H168 L40,168 Z", stroke="#d8b46a", stroke_width=1.5))(photo_corner)


def pushpin(colour):
    art = Art(300, 380)
    across = lambda w: art.linear(-w, 0, w, 0, (0, dark(colour, 0.35)), (0.25, colour), (0.4, light(colour, 0.55)),
                                  (0.55, colour), (1, dark(colour, 0.5)))
    steel = art.linear(-5, 0, 5, 0, (0, "#7d8790"), (0.4, "#f4f7f9"), (1, "#66707a"))
    top = art.radial(-18, -8, 70, (0, light(colour, 0.6)), (0.5, light(colour, 0.12)), (1, dark(colour, 0.12)))
    pin = (
        path("M-5,120 H5 L4,215 L0,240 L-4,215 Z", steel)
        + path("M-62,104 A62,20 0 0 0 62,104 V92 H-62 Z", across(62))
        + ellipse(0, 92, 62, 20, light(colour, 0.12))
        + path("M-27,92 A27,9 0 0 0 27,92 C24,60 28,30 40,4 H-40 C-28,30 -24,60 -27,92 Z", across(36))
        + path("M-52,0 V12 A52,17 0 0 0 52,12 V0 Z", across(52))
        + ellipse(0, 0, 52, 17, top)
        + ellipse(-16, -4, 17, 4, WHITE, opacity=0.6)
    )
    art.add(turned(pin, 28, 185, 60, 1.15))
    return art


picture(TAPE, "Pushpin Red", "#d23b35")(pushpin)
picture(TAPE, "Pushpin Teal", "#1f8f8c")(pushpin)


def wire(d, metal, width):
    joined = dict(stroke_linecap="round", stroke_linejoin="round")
    return (
        path(d, stroke=dark(metal, 0.55), stroke_width=width, **joined)
        + path(d, stroke=metal, stroke_width=width * 0.72, **joined)
        + group(path(d, stroke=light(metal, 0.75), stroke_width=width * 0.26, **joined),
                transform=f"translate({-width * 0.12:.2f} {-width * 0.12:.2f})")
    )


@picture(TAPE, "Paperclip Silver")
def paperclip():
    art = Art(170, 450)
    art.add(wire("M55,140 V325 A30,30 0 0 0 115,325 V80 A45,45 0 0 0 25,80 V370 A60,60 0 0 0 145,370 V130", "#aab4bc", 12))
    return art


@picture(TAPE, "Paperclip Heart")
def heart_clip():
    art = Art(340, 340)
    d = ("M170,215 V120 C170,60 60,20 28,100 C2,175 100,250 170,315 C240,250 338,175 312,100 "
         "C290,45 225,45 198,85 V170")
    art.add(wire(d, "#d08a5c", 12))
    return art


@picture(TAPE, "Binder Clip")
def binder_clip():
    art = Art(320, 380)
    arm = "M130,215 L112,70 C106,22 214,22 208,70 L190,215"
    face = art.linear(0, 190, 0, 350, (0, "#5a5f66"), (0.12, "#34383d"), (0.8, "#24272b"), (1, "#121416"))
    art.add(wire(arm, "#b4bcc2", 11), path("M62,196 H258 L300,340 H20 Z", face, stroke="#17191b", stroke_width=6, stroke_linejoin="round"))
    art.add(path("M70,204 H250", stroke=WHITE, stroke_opacity=0.4, stroke_width=4, stroke_linecap="round"))
    art.add(rect(14, 334, 292, 22, art.linear(0, 334, 0, 356, (0, "#6b7178"), (0.5, "#2b2e32"), (1, "#111214")), 11))
    art.add(rect(112, 186, 24, 24, "#2a2d31", 6), rect(184, 186, 24, 24, "#2a2d31", 6))
    return art


@picture(TAPE, "Brad Brass")
def brad():
    art = Art(120, 120)
    dome = art.radial(44, 40, 72, (0, "#fff6d2"), (0.25, "#ecc66b"), (0.7, "#b98a30"), (1, "#6f4c12"))
    art.add(circle(60, 60, 54, "#6f4c12"), circle(60, 60, 51, dome), ellipse(43, 38, 15, 9, WHITE, opacity=0.7, transform="rotate(-38 43 38)"))
    return art


def button(colour, thread):
    art = Art(220, 220)
    rim = art.linear(30, 20, 190, 200, (0, light(colour, 0.5)), (0.5, colour), (1, dark(colour, 0.35)))
    dish = art.linear(50, 50, 170, 170, (0, dark(colour, 0.25)), (0.5, colour), (1, light(colour, 0.35)))
    art.add(circle(110, 110, 102, dark(colour, 0.45)), circle(110, 110, 99, rim), circle(110, 110, 74, dish),
            circle(110, 110, 69, colour))
    for x, y in ((88, 88), (132, 88), (88, 132), (132, 132)):
        art.add(circle(x, y, 11, dark(colour, 0.7)), circle(x + 1.5, y + 2, 9, dark(colour, 0.85)))
    for a in ("M88,88 L132,132", "M132,88 L88,132"):
        art.add(path(a, stroke=dark(thread, 0.45), stroke_width=11, stroke_linecap="round"),
                path(a, stroke=thread, stroke_width=8, stroke_linecap="round"),
                path(a, stroke=dark(thread, 0.3), stroke_width=8, stroke_dasharray="1.5 5"))
    art.add(path("M32,86 A82,82 0 0 1 86,32", stroke=WHITE, stroke_opacity=0.65, stroke_width=9, stroke_linecap="round"))
    return art


picture(TAPE, "Button Blue", "#5d9fc0", CREAM)(button)


# ---- ribbons and tags ----


def swallowtail(w, top, bottom, cut):
    mid = (top + bottom) / 2
    return f"M8,{top} H{w - 8} L{w - 8 - cut},{mid} L{w - 8},{bottom} H8 L{8 + cut},{mid} Z"


@picture(RIBBONS, "Ribbon Satin Rose")
def satin():
    art = Art(1200, 140)
    d = swallowtail(1200, 8, 132, 52)
    c = "#d9798b"
    shine = art.linear(0, 8, 0, 132, (0, dark(c, 0.12)), (0.12, c), (0.35, light(c, 0.55)), (0.55, c), (0.88, dark(c, 0.14)), (1, light(c, 0.1)))
    along = art.linear(0, 0, 1200, 0, (0, "#000000", 0.12), (0.2, WHITE, 0.14), (0.42, "#000000", 0.07), (0.65, WHITE, 0.16), (1, "#000000", 0.12))
    art.add(group(path(d, shine) + path(d, along), filter=art.grain(0.25, 0.01, 0.7)))
    for y in (17, 123):
        art.add(group(path(f"M8,{y} H1192", stroke=light(c, 0.5), stroke_width=2.5), clip_path=art.clip(d)))
    return art


@picture(RIBBONS, "Ribbon Grosgrain Stripe")
def grosgrain():
    art = Art(1200, 130)
    d = swallowtail(1200, 8, 122, 48)
    bands = rect(0, 8, 1200, 114, NAVY) + rect(0, 28, 1200, 14, CREAM) + rect(0, 50, 1200, 30, CORAL) + rect(0, 88, 1200, 14, CREAM)
    ribs = art.pattern(7, 10, rect(0, 0, 3, 10, "#000000", opacity=0.2) + rect(3, 0, 1.5, 10, WHITE, opacity=0.22))
    art.add(group(bands + path(d, ribs), clip_path=art.clip(d)))
    return art


@picture(RIBBONS, "Lace Trim")
def lace():
    art = Art(1200, 150)
    n, step = 20, 58
    left = 20
    edge = f"M{left},12 H{left + n * step} V84 " + "".join(f"a29,34 0 0 1 -{step},0 " for _ in range(n)) + "Z"
    holes = ""
    for i in range(n):
        x = left + step * (i + 0.5)
        for k in range(5):  # a fan of eyelets in each scallop
            a = math.radians(20 + 35 * k)
            cx, cy = x + 17 * math.cos(a), 84 + 20 * math.sin(a)
            holes += f"M{cx - 3.6:.2f},{cy:.2f} a3.6,3.6 0 1 0 7.2,0 a3.6,3.6 0 1 0 -7.2,0 Z "
        for k in range(6):  # and a flower of six above it
            a = math.radians(60 * k)
            cx, cy = x + 13 * math.cos(a), 58 + 13 * math.sin(a)
            holes += f"M{cx - 4.5:.2f},{cy:.2f} a4.5,4.5 0 1 0 9,0 a4.5,4.5 0 1 0 -9,0 Z "
        for dx in (-14.5, 14.5):
            holes += f"M{x + dx - 8:.2f},24 h16 v9 h-16 Z "
    art.add(path(edge + holes, "#fffaf0", fill_rule="evenodd", stroke="#cdbfa6", stroke_width=1.6))
    art.add(stitches(f"M{left + 6},17.5 H{left + n * step - 6}", "#efe4d0", 2.5, "8 6"))
    return art


def bow(colour, print_=None):
    art = Art(820, 600)
    up = art.linear(80, 60, 330, 340, (0, light(colour, 0.35)), (0.45, colour), (1, dark(colour, 0.4)))
    tail = art.linear(400, 240, 220, 540, (0, dark(colour, 0.45)), (0.3, colour), (0.6, light(colour, 0.25)), (1, dark(colour, 0.12)))
    inside = art.linear(90, 120, 330, 260, (0, dark(colour, 0.35)), (1, dark(colour, 0.65)))
    outer = "M410,215 C340,95 170,25 90,85 C35,130 40,300 95,335 C180,385 340,300 410,235 Z"
    inner = "M392,222 C320,150 200,105 142,142 C108,166 112,262 146,280 C205,306 320,262 392,226 Z"
    strip = "M388,235 C345,330 275,430 175,520 L248,517 L284,582 C360,480 420,370 440,250 Z"
    fold = "M410,222 C350,170 270,120 190,92 C280,110 360,155 410,212 Z M410,232 C350,275 270,320 185,342 C280,335 360,300 410,242 Z"
    pattern = art.pattern(*print_) if print_ else None
    side = ""
    for d, fill in ((strip, tail), (outer, up)):
        side += path(d, fill)
        if pattern:
            side += path(d, pattern)
        side += path(d, stroke=dark(colour, 0.5), stroke_width=2.5, stroke_linejoin="round")
    side += path(inner, inside) + path(fold, dark(colour, 0.6), opacity=0.45)
    side += path("M120,100 C80,140 75,250 108,300", stroke=WHITE, stroke_opacity=0.35, stroke_width=9, stroke_linecap="round")
    art.add(side, group(side, transform="translate(820 0) scale(-1 1)"))
    knot = "M362,178 C390,164 430,164 458,178 C470,205 470,250 458,276 C430,290 390,290 362,276 C350,250 350,205 362,178 Z"
    art.add(path(knot, art.linear(355, 0, 465, 0, (0, dark(colour, 0.35)), (0.35, light(colour, 0.35)), (0.65, colour), (1, dark(colour, 0.4)))))
    if pattern:
        art.add(path(knot, pattern))
    art.add(path(knot, stroke=dark(colour, 0.5), stroke_width=2.5))
    art.add(path("M385,180 C378,210 378,245 386,274 M432,178 C440,210 440,245 431,276", stroke=dark(colour, 0.6), stroke_opacity=0.5, stroke_width=4, stroke_linecap="round"))
    return art


picture(RIBBONS, "Bow Red", "#c8343c")(bow)
picture(RIBBONS, "Bow Dotted Navy", "#3a5a86", (44, 44, circle(11, 11, 6, WHITE) + circle(33, 33, 6, WHITE)))(bow)


@picture(RIBBONS, "Banner Scroll")
def banner():
    art = Art(1100, 270)
    c = MUSTARD
    for flip in ("", "translate(1100 0) scale(-1 1)"):
        end = art.linear(20, 0, 230, 0, (0, c), (0.7, dark(c, 0.12)), (1, dark(c, 0.35)))
        art.add(group(path("M12,95 C80,80 160,84 232,98 V232 C160,218 80,214 12,229 L62,160 Z", end) +
                      path("M160,190 L232,232 V200 Z", dark(c, 0.62)), transform=flip))
    front = "M160,54 C400,2 700,2 940,54 V190 C700,138 400,138 160,190 Z"
    art.add(path(front, art.linear(160, 0, 940, 0, (0, dark(c, 0.14)), (0.2, light(c, 0.2)), (0.5, light(c, 0.4)), (0.8, light(c, 0.2)), (1, dark(c, 0.14)))))
    art.add(stitches("M178,68 C410,20 690,20 922,68 M178,168 C410,120 690,120 922,168", WHITE, 4))
    return art


@picture(RIBBONS, "Bunting")
def bunting():
    art = Art(1300, 300)
    at = lambda t: (20 + 1260 * t, 24 + 4 * 78 * t * (1 - t))
    grain = art.grain(0.5)
    dots = art.pattern(26, 26, circle(7, 7, 4, WHITE, opacity=0.85) + circle(20, 20, 4, WHITE, opacity=0.85))
    bars = art.pattern(24, 24, rect(0, 0, 9, 24, WHITE, opacity=0.75), 45)
    for i, colour in enumerate((CORAL, MUSTARD, TEAL, BLUSH, NAVY, CORAL, SAGE)):
        (x1, y1), (x2, y2) = at((i + 0.08) / 7), at((i + 0.92) / 7)
        length = math.hypot(x2 - x1, y2 - y1)
        d = f"M0,0 H{length:.1f} L{length / 2:.1f},165 Z"
        flag = path(d, colour) + (path(d, (dots, bars)[i // 2 % 2]) if i % 2 == 0 else "")
        shade = path(d, art.linear(0, 0, 0, 40, (0, "#000000", 0.25), (1, "#000000", 0)))
        inside = f"M20,11 H{length - 20:.1f} L{length / 2:.1f},138 Z"
        art.add(turned(group(flag + shade, filter=grain) + stitches(inside, CREAM, 2.5, "9 7"),
                       math.degrees(math.atan2(y2 - y1, x2 - x1)), x1, y1))
    cord = "M8,18 Q650,186 1292,18"
    art.add(path(cord, stroke="#7a5a38", stroke_width=9, stroke_linecap="round"),
            path(cord, stroke="#d9b98c", stroke_width=6, stroke_dasharray="7 4"))
    return art


def eyelet(art, x, y, r, metal="#c9a25a"):
    return path(f"{hole(x, y, r)} {hole(x, y, r / 2)}", metal, fill_rule="evenodd", filter=art.puffy(3, 4, 0.7))


def hole(x, y, r):
    return f"M{x - r},{y} a{r},{r} 0 1 0 {2 * r},0 a{r},{r} 0 1 0 {-2 * r},0 Z"


@picture(RIBBONS, "Gift Tag Kraft")
def gift_tag():
    art = Art(340, 640)
    d = "M100,150 H240 L310,226 V610 Q310,624 296,624 H44 Q30,624 30,610 V226 Z " + hole(170, 212, 13)
    art.add(group(path(d, KRAFT, fill_rule="evenodd"), filter=art.grain(0.7, 0.35)))
    art.add(stitches("M112,170 H228 L290,236 V604 H50 V236 Z", CREAM, 3.5, "13 9"))
    art.add(eyelet(art, 170, 212, 26))
    for d in ("M166,206 C140,130 120,60 60,14", "M172,206 C190,130 230,80 262,10"):
        art.add(path(d, stroke="#8d2f2b", stroke_width=9, stroke_linecap="round"),
                path(d, stroke="#f3e6d2", stroke_width=7, stroke_dasharray="8 8"),
                path(d, stroke="#d5534c", stroke_width=7, stroke_dasharray="8 8", stroke_dashoffset=8))
    return art


def scallops(cx, cy, r, n, bump):
    pts = [(cx + r * math.cos(2 * math.pi * i / n), cy + r * math.sin(2 * math.pi * i / n)) for i in range(n)]
    return f"M{pts[0][0]:.2f},{pts[0][1]:.2f} " + "".join(f"A{bump},{bump} 0 0 1 {x:.2f},{y:.2f} " for x, y in pts[1:] + pts[:1]) + "Z"


@picture(RIBBONS, "Scalloped Label")
def scalloped_label():
    art = Art(480, 480)
    art.add(group(path(scallops(240, 240, 212, 24, 28), TEAL), filter=art.grain(0.5)))
    art.add(circle(240, 240, 186, dark(TEAL, 0.35)), group(circle(240, 240, 183, CREAM), filter=art.grain(0.35)))
    art.add(stitches("M240,74 A166,166 0 1 1 239.9,74", CORAL, 4.5, "15 11"))
    return art


@picture(RIBBONS, "Stitched Label")
def stitched_label():
    art = Art(700, 340)
    d = "M60,14 H640 A46,46 0 0 0 686,60 V280 A46,46 0 0 0 640,326 H60 A46,46 0 0 0 14,280 V60 A46,46 0 0 0 60,14 Z"
    inside = "M72,36 H628 A56,56 0 0 0 664,72 V268 A56,56 0 0 0 628,304 H72 A56,56 0 0 0 36,268 V72 A56,56 0 0 0 72,36 Z"
    weave = art.pattern(6, 6, rect(0, 0, 3, 3, "#000000", opacity=0.06) + rect(3, 3, 3, 3, "#000000", opacity=0.06))
    art.add(group(path(d, "#f7e7d3") + path(d, weave), filter=art.grain(0.5)), path(d, stroke=dark("#d9bd98", 0.15), stroke_width=3))
    art.add(stitches(inside, CORAL, 5, "18 11"))
    return art


@picture(RIBBONS, "Ticket")
def ticket():
    art = Art(620, 280)
    bites = lambda x, way: "".join(f"a11,11 0 0 0 0,{way * 22} v{way * 9.2:.1f} " for _ in range(8))
    d = f"M14,14 H606 V15.6 v4.6 {bites(606, 1)}V266 H14 V264.4 v-4.6 {bites(14, -1)}Z"
    c = "#e8a08f"
    art.add(group(path(d, c), filter=art.grain(0.65, 0.4)))
    art.add(rect(52, 36, 516, 208, "none", 8, stroke=dark(c, 0.5), stroke_width=5), rect(63, 47, 494, 186, "none", 4, stroke=dark(c, 0.5), stroke_width=2))
    art.add(path("M150,48 V232 M470,48 V232", stroke=dark(c, 0.5), stroke_width=3, stroke_dasharray="9 8"))
    for x in (107, 513):
        art.add(turned(path(STAR, dark(c, 0.5)), 0, x, 142, 0.17))
    return art


def tab(colour):
    art = Art(320, 170)
    d = "M14,156 V62 Q14,14 62,14 H258 Q306,14 306,62 V156 Z"
    art.add(group(path(d, colour) + path(d, art.linear(0, 14, 0, 156, (0, WHITE, 0.25), (0.6, WHITE, 0), (1, "#000000", 0.12))), filter=art.grain(0.5)))
    art.add(rect(50, 46, 220, 74, CREAM, 10), rect(50, 46, 220, 74, "none", 10, stroke=dark(colour, 0.35), stroke_width=2.5))
    art.add(stitches("M28,150 V64 Q28,28 64,28 H256 Q292,28 292,64 V150", WHITE, 3, "11 8"))
    return art


picture(RIBBONS, "Index Tab Sage", SAGE)(tab)


@picture(RIBBONS, "Rosette")
def rosette():
    art = Art(480, 680)
    c = "#4d7fb3"
    for angle, d in ((14, 1), (-14, -1)):
        tail = "M-52,0 H52 V390 L0,345 L-52,390 Z"
        fill = art.linear(-52, 0, 52, 0, (0, dark(c, 0.3)), (0.3, light(c, 0.15)), (0.7, c), (1, dark(c, 0.3)))
        art.add(turned(path(tail, fill) + path("M-36,0 V366 M36,0 V366", stroke=CREAM, stroke_width=5), angle, 240 - 40 * d, 250))
    n = 30
    for i in range(n):  # pleats: each goes from light to dark
        a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        p = lambda r, t: (240 + r * math.cos(t), 240 + r * math.sin(t))
        (x1, y1), (x2, y2), (x0, y0) = p(216, a), p(216, b), p(238, (a + b) / 2)
        d = f"M240,240 L{x1:.2f},{y1:.2f} Q{x0:.2f},{y0:.2f} {x2:.2f},{y2:.2f} Z"
        art.add(path(d, art.linear(round(x1, 1), round(y1, 1), round(x2, 1), round(y2, 1), (0, light(c, 0.4)), (0.55, c), (1, dark(c, 0.45)))))
    art.add(circle(240, 240, 142, dark(c, 0.55), opacity=0.45), path(scallops(240, 240, 128, 20, 21), MUSTARD, filter=art.puffy(4, 3, 0.2)))
    art.add(group(circle(240, 240, 112, CREAM), filter=art.grain(0.35)), stitches("M240,140 A100,100 0 1 1 239.9,140", c, 3.5, "11 8"))
    return art


# ---- hearts, stars and stickers ----

# Both are drawn about 0,0 and some 400 across.
HEART = "M0,185 C-60,125 -200,40 -200,-70 C-200,-150 -140,-190 -90,-190 C-45,-190 -12,-160 0,-120 C12,-160 45,-190 90,-190 C140,-190 200,-150 200,-70 C200,40 60,125 0,185 Z"
STAR = polygon([(200 * (1 if i % 2 == 0 else 0.46) * math.sin(math.pi * i / 5), -200 * (1 if i % 2 == 0 else 0.46) * math.cos(math.pi * i / 5)) for i in range(10)])


def cut(d, colour, x, y, scale, art, thread=CREAM, print_=None, angle=0, soft=7):
    """A shape cut from felt, with a stitched line inside its edge."""
    round_ = dict(stroke_width=24, stroke_linejoin="round")
    body = path(d, colour, stroke=colour, **round_)
    if print_:
        body += path(d, print_)
    body = group(group(body, filter=art.grain(0.6, 0.3)), filter=art.puffy(soft, 5, 0.15))
    return turned(body + group(stitches(d, thread, 7, "24 15"), transform="scale(0.84)"), angle, x, y, scale)


@picture(STICKERS, "Heart Red Felt")
def heart_red():
    art = Art(460, 440)
    art.add(cut(HEART, "#cf3f44", 230, 222, 1, art))
    return art


@picture(STICKERS, "Heart Dotted")
def heart_dotted():
    art = Art(460, 440)
    dots = art.pattern(56, 56, circle(14, 14, 9, WHITE) + circle(42, 42, 9, WHITE))
    art.add(cut(HEART, "#ee94a2", 230, 222, 1, art, BERRY, dots))
    return art


@picture(STICKERS, "Heart Trio")
def heart_trio():
    art = Art(620, 380)
    art.add(cut(HEART, TEAL, 130, 230, 0.52, art, angle=-16), cut(HEART, MUSTARD, 490, 230, 0.52, art, angle=16),
            cut(HEART, CORAL, 310, 170, 0.72, art))
    return art


@picture(STICKERS, "Star Yellow Felt")
def star_felt():
    art = Art(470, 450)
    art.add(cut(STAR, "#f0bd45", 235, 238, 1, art, "#b5651d"))
    return art


@picture(STICKERS, "Star Gold")
def star_gold():
    art = Art(440, 420)
    points = [(210 * (1 if i % 2 == 0 else 0.42) * math.sin(math.pi * i / 5), -210 * (1 if i % 2 == 0 else 0.42) * math.cos(math.pi * i / 5)) for i in range(10)]
    faces = ""
    for i in range(10):  # ten flat faces, each as bright as it faces the light
        (x1, y1), (x2, y2) = points[i], points[(i + 1) % 10]
        nx, ny = (y2 - y1), -(x2 - x1)
        lit = 0.5 + 0.5 * (-0.55 * nx - 0.83 * ny) / math.hypot(nx, ny)
        face = mix("#8f6414", "#ffe9a3", lit)
        faces += path(polygon([(0, 0), (x1, y1), (x2, y2)]), face, stroke=face, stroke_width=1.2, stroke_linejoin="round")
    art.add(turned(faces, 0, 220, 222))
    return art


@picture(STICKERS, "Star Scatter")
def star_scatter():
    art = Art(700, 420)
    for x, y, s, a, c in ((130, 250, 0.5, -14, CORAL), (330, 150, 0.62, 8, MUSTARD), (560, 230, 0.54, 18, TEAL),
                          (240, 350, 0.2, 20, NAVY), (450, 340, 0.24, -10, BLUSH), (190, 80, 0.18, 0, SKY), (480, 60, 0.2, 12, SAGE)):
        round_ = dict(stroke_width=30, stroke_linejoin="round")
        art.add(turned(path(STAR, c, stroke=c, filter=art.puffy(7, 5, 0.25), **round_), a, x, y, s))
    return art


def sticker(art, shapes, border=26):
    """A die-cut sticker: a white edge all round the picture, with a thin grey line at the cut."""
    edge = dict(stroke_linejoin="round", stroke_linecap="round")
    art.add("".join(path(d, "#d5d0c8", stroke="#d5d0c8", stroke_width=border + 4, **edge) for d in shapes),
            "".join(path(d, WHITE, stroke=WHITE, stroke_width=border, **edge) for d in shapes))


def face(x, y, s=1):
    """Two eyes, a smile and pink cheeks."""
    return turned(circle(-34, 0, 8, "#3a2c2c") + circle(34, 0, 8, "#3a2c2c") + circle(-31, -3, 2.6, WHITE) + circle(37, -3, 2.6, WHITE)
                  + path("M-17,12 Q0,32 17,12", stroke="#3a2c2c", stroke_width=6, stroke_linecap="round")
                  + ellipse(-56, 18, 13, 8, "#f08a80", opacity=0.7) + ellipse(56, 18, 13, 8, "#f08a80", opacity=0.7), 0, x, y, s)


@picture(STICKERS, "Sticker Sun")
def sun():
    art = Art(480, 480)
    rays = []
    for i in range(12):
        a = 2 * math.pi * i / 12
        far = 212 if i % 2 == 0 else 186
        rays.append(polygon([(240 + r * math.cos(a + t), 240 + r * math.sin(a + t)) for r, t in ((134, -0.19), (far, 0), (134, 0.19))]))
    disc = hole(240, 240, 118)
    sticker(art, rays + [disc])
    art.add(*(path(d, MUSTARD if i % 2 else "#f08a4b", stroke=MUSTARD if i % 2 else "#f08a4b", stroke_width=6, stroke_linejoin="round") for i, d in enumerate(rays)))
    art.add(path(disc, art.radial(210, 200, 170, (0, "#ffe58a"), (1, "#f7bd3c"))), face(240, 236, 1.25))
    return art


@picture(STICKERS, "Sticker Cloud")
def cloud():
    art = Art(560, 380)
    d = "M150,290 A78,78 0 0 1 128,138 A112,112 0 0 1 336,92 A84,84 0 0 1 448,176 A58,58 0 0 1 436,290 Z"
    sticker(art, [d])
    art.add(path(d, art.linear(0, 40, 0, 290, (0, "#d9eff8"), (1, "#8cc3e0"))), face(290, 200, 1.2))
    return art


@picture(STICKERS, "Sticker Rainbow")
def rainbow():
    art = Art(620, 400)
    arc = lambda r: f"M{310 - r},290 A{r},{r} 0 0 1 {310 + r},290"
    band = "M80,290 A230,230 0 0 1 540,290 H420 A110,110 0 0 0 200,290 Z"
    puff = lambda x: f"M{x - 60},338 A34,34 0 0 1 {x - 56},272 A44,44 0 0 1 {x + 26},258 A40,40 0 0 1 {x + 62},338 Z"
    sticker(art, [band, puff(138), puff(482)])
    for i, c in enumerate((CORAL, "#f29e5c", "#f6cf65", "#86bd8f", "#6fa9cf", "#9a86bd")):
        art.add(path(arc(220 - 20 * i), stroke=c, stroke_width=20.6))
    fluff = art.linear(0, 230, 0, 340, (0, WHITE), (1, "#dce8f0"))
    art.add(*(path(puff(x), fluff, stroke="#b9cbd8", stroke_width=3) for x in (138, 482)))
    return art


@picture(STICKERS, "Sticker Camera")
def camera():
    art = Art(560, 440)
    body = "M80,120 H180 L206,72 H354 L380,120 H480 Q510,120 510,150 V360 Q510,390 480,390 H80 Q50,390 50,360 V150 Q50,120 80,120 Z"
    sticker(art, [body, "M100,120 V98 H156 V120 Z"])
    art.add(rect(100, 96, 56, 30, NAVY, 6), path(body, TEAL))
    art.add(group(rect(50, 180, 460, 130, dark(TEAL, 0.42)) + rect(50, 172, 460, 8, CREAM) + rect(50, 310, 460, 8, CREAM), clip_path=art.clip(body)))
    art.add(circle(280, 245, 112, CREAM), circle(280, 245, 98, NAVY), circle(280, 245, 76, art.radial(255, 215, 110, (0, "#9fd0e6"), (0.5, "#3f7796"), (1, "#16273a"))),
            circle(280, 245, 34, "#122030"), ellipse(248, 210, 20, 13, WHITE, opacity=0.8, transform="rotate(-38 248 210)"), circle(312, 276, 8, WHITE, opacity=0.5))
    art.add(rect(238, 88, 84, 30, CREAM, 6), rect(246, 94, 68, 18, NAVY, 4), circle(452, 148, 13, CORAL))
    return art


@picture(STICKERS, "Speech Bubble")
def bubble():
    art = Art(560, 440)
    d = "M280,40 C420,40 518,102 518,192 C518,282 420,340 290,342 C250,382 200,402 130,404 C164,378 178,352 178,326 C94,302 42,256 42,192 C42,102 140,40 280,40 Z"
    sticker(art, [d])
    art.add(path(d, SKY), group(path(d, art.pattern(34, 34, circle(9, 9, 4, WHITE) + circle(26, 26, 4, WHITE)), opacity=0.55)))
    art.add(ellipse(280, 190, 196, 112, WHITE))
    return art


@picture(STICKERS, "Balloons")
def balloons():
    art = Art(500, 700)
    for x, y, a, c in ((130, 180, -14, MUSTARD), (370, 180, 14, TEAL), (250, 140, 0, CORAL)):
        r = math.radians(a)
        nx, ny = x - 146 * math.sin(r), y + 146 * math.cos(r)
        art.add(path(f"M{nx:.1f},{ny:.1f} C{nx:.1f},{ny + 140:.1f} 250,470 250,560", stroke="#7d7268", stroke_width=3.5))
        glow = art.radial(-35, -50, 170, (0, light(c, 0.55)), (0.45, c), (1, dark(c, 0.32)))
        shape = "M0,128 C-60,110 -104,40 -104,-20 C-104,-84 -58,-126 0,-126 C58,-126 104,-84 104,-20 C104,40 60,110 0,128 Z"
        art.add(turned(path("M-13,146 L0,122 L13,146 Z", dark(c, 0.3), stroke=dark(c, 0.3), stroke_width=5, stroke_linejoin="round")
                       + path(shape, glow) + ellipse(-46, -62, 14, 30, WHITE, opacity=0.55, transform="rotate(28 -46 -62)"), a, x, y))
    art.add(path("M250,560 C240,600 262,640 246,690", stroke="#7d7268", stroke_width=3.5, stroke_linecap="round"))
    loop = "M250,560 C215,520 175,530 182,560 C188,588 226,580 250,560 C285,520 325,530 318,560 C312,588 274,580 250,560 Z"
    art.add(path(loop, BERRY, stroke=dark(BERRY, 0.4), stroke_width=2), circle(250, 560, 11, dark(BERRY, 0.2)))
    return art


# ---- botanicals and frames ----


def leaf(art, length, width, colour, ribs=5):
    """A leaf from 0,0 pointing up: a light half, a dark half and its veins."""
    l, w = length, width / 2
    half = lambda s: f"M0,0 C{s * w * 1.25:.1f},{-l * 0.22:.1f} {s * w * 1.15:.1f},{-l * 0.68:.1f} 0,{-l} Z"
    out = path(half(-1), art.linear(-w, 0, 0, 0, (0, light(colour, 0.28)), (1, light(colour, 0.06))))
    out += path(half(1), art.linear(0, 0, w, 0, (0, dark(colour, 0.16)), (1, dark(colour, 0.02))))
    veins = f"M0,8 V{-l * 0.94:.1f} "
    for i in range(1, ribs + 1):
        y = -l * (0.08 + 0.68 * i / (ribs + 1))
        reach = w * 0.68 * math.sin(math.pi * (0.2 + 0.62 * i / (ribs + 1)))
        veins += f"M0,{y:.1f} L{-reach:.1f},{y - l * 0.09:.1f} M0,{y:.1f} L{reach:.1f},{y - l * 0.09:.1f} "
    return out + path(veins, stroke=light(colour, 0.5), stroke_opacity=0.7, stroke_width=max(1.4, width / 40), stroke_linecap="round")


def along(points, t):
    """A point on a cubic curve, and the way it heads (0 is up)."""
    u = 1 - t
    p = [u**3 * a + 3 * u * u * t * b + 3 * u * t * t * c + t**3 * d for a, b, c, d in zip(*points)]
    v = [u * u * (b - a) + 2 * u * t * (c - b) + t * t * (d - c) for a, b, c, d in zip(*points)]
    return p[0], p[1], math.degrees(math.atan2(v[0], -v[1]))


def stem(points, colour, width):
    a, b, c, d = points
    return path(f"M{a[0]},{a[1]} C{b[0]},{b[1]} {c[0]},{c[1]} {d[0]},{d[1]}", stroke=colour, stroke_width=width, stroke_linecap="round")


@picture(BOTANICALS, "Leaf Sprig")
def sprig():
    art = Art(480, 720)
    line, c = ((210, 700), (190, 520), (300, 300), (250, 170)), "#6f9a62"
    art.add(stem(line, dark(c, 0.35), 8))
    for i in range(6):
        x, y, a = along(line, 0.2 + 0.14 * i)
        for side in (-1, 1):
            art.add(turned(leaf(art, 178 - 14 * i, 72 - 5 * i, c), a + side * (58 - 3 * i), x, y))
    x, y, a = along(line, 0.98)
    art.add(turned(leaf(art, 148, 60, c), a, x, y))
    return art


@picture(BOTANICALS, "Eucalyptus")
def eucalyptus():
    art = Art(520, 840)
    line = ((120, 820), (160, 600), (400, 380), (330, 90))
    art.add(stem(line, "#8a7a62", 7))
    for i in range(10):
        x, y, a = along(line, 0.12 + 0.092 * i)
        size = 1 - 0.058 * i
        c = mix("#86a99a", "#a9c3b2", (i * 37 % 10) / 10)
        for side in (-1, 1):
            face_ = art.radial(-14, -62, 90, (0, light(c, 0.4)), (1, dark(c, 0.14)))
            disc = path("M0,0 C-62,-12 -66,-98 0,-108 C66,-98 62,-12 0,0 Z", face_, stroke=dark(c, 0.3), stroke_width=1.6)
            disc += path("M0,0 V-88 M0,-34 L-24,-58 M0,-34 L24,-58", stroke=light(c, 0.6), stroke_opacity=0.75, stroke_width=2.2)
            art.add(turned(disc, a + side * 62, x, y, round(size, 3)))
    x, y, a = along(line, 1)
    art.add(turned(leaf(art, 66, 34, "#9dbba9", 2), a, x, y + 8))
    return art


@picture(BOTANICALS, "Fern")
def fern():
    art = Art(520, 860)
    line, c = ((250, 845), (270, 600), (300, 330), (200, 40)), "#4f8a55"
    art.add(stem(line, dark(c, 0.3), 6))
    for i in range(24):
        t = 0.14 + 0.036 * i
        x, y, a = along(line, t)
        size = 205 * math.sin(math.pi * min(1, 0.32 + 0.68 * (1 - t))) ** 0.8 * (1.02 - t) ** 0.35
        for side in (-1, 1):
            art.add(turned(leaf(art, round(max(size, 22), 1), round(max(size * 0.2, 9), 1), mix(c, "#7fb36a", t), 0), a + side * (66 - 22 * t), x, y))
    return art


@picture(BOTANICALS, "Autumn Leaf")
def autumn():
    art = Art(560, 640)
    half = [(0, -290), (38, -215), (84, -232), (72, -128), (140, -196), (156, -154), (236, -172), (206, -100), (244, -72),
            (150, -2), (168, 44), (60, 32), (10, 60)]
    d = polygon(half + [(-x, y) for x, y in reversed(half[1:])])
    fill = art.radial(0, 20, 330, (0, "#f3b43f"), (0.45, "#e07a2f"), (1, "#b5382a"))
    body = path(d, fill, stroke=fill, stroke_width=10, stroke_linejoin="round")
    veins = "M0,60 V-262 M0,40 L196,-134 M0,40 L-196,-134 M0,44 L136,32 M0,44 L-136,32 M0,-70 L52,-168 M0,-70 L-52,-168 M92,-42 L170,-60 M-92,-42 L-170,-60 M92,-42 L112,-128 M-92,-42 L-112,-128"
    stalk = path("M0,50 C4,130 -14,200 -40,262", stroke="#8c3b22", stroke_width=11, stroke_linecap="round")
    art.add(turned(stalk + group(body, filter=art.grain(0.7, 0.05)) + path(veins, stroke="#ffd98a", stroke_opacity=0.75, stroke_width=4, stroke_linecap="round"), 10, 290, 330))
    return art


def petals(art, n, length, width, colour, inner, offset=0):
    out = ""
    w = width / 2
    d = f"M0,0 C{-w * 1.1:.1f},{-length * 0.35:.1f} {-w * 1.2:.1f},{-length:.1f} 0,{-length} C{w * 1.2:.1f},{-length:.1f} {w * 1.1:.1f},{-length * 0.35:.1f} 0,0 Z"
    fill = art.linear(0, 0, 0, -length, (0, inner), (0.55, colour), (1, light(colour, 0.25)))
    one = path(d, fill, stroke=dark(colour, 0.3), stroke_opacity=0.55, stroke_width=1.8)
    one += path(f"M0,{-length * 0.3:.1f} V{-length * 0.82:.1f} M{-w * 0.3:.1f},{-length * 0.35:.1f} L{-w * 0.42:.1f},{-length * 0.75:.1f} M{w * 0.3:.1f},{-length * 0.35:.1f} L{w * 0.42:.1f},{-length * 0.75:.1f}",
                stroke=dark(colour, 0.3), stroke_opacity=0.28, stroke_width=2, stroke_linecap="round")
    for i in range(n):
        out += turned(one, offset + 360 * i / n)
    return out


def seeds(r, colour, seed):
    """A flower's middle: rings of small dots."""
    out = circle(0, 0, r, dark(colour, 0.25))
    for i in range(int(r * r / 14)):
        k = math.sqrt(i * 14) * 0.96
        a = i * 2.39996
        out += circle(k * math.cos(a), k * math.sin(a), 2.9, mix(light(colour, 0.35), dark(colour, 0.2), (i * 7 % 10) / 10))
    return out


@picture(BOTANICALS, "Daisy")
def daisy():
    art = Art(440, 440)
    art.add(turned(petals(art, 14, 205, 66, "#efeae0", "#cfc7b4", 12.8) + petals(art, 14, 196, 62, "#fbf8f1", "#d8d0bd") + seeds(52, "#eeb12f", 1), 0, 220, 220))
    return art


@picture(BOTANICALS, "Sunflower")
def sunflower():
    art = Art(560, 560)
    art.add(turned(petals(art, 18, 265, 76, "#e79a1e", "#a65b12", 10) + petals(art, 18, 240, 70, "#f8c22e", "#cf7d16") + seeds(100, "#6d4120", 2), 0, 280, 280))
    return art


def blossom(art, colour, middle):
    return petals(art, 5, 100, 104, colour, dark(colour, 0.3)) + seeds(19, middle, 3)


@picture(BOTANICALS, "Tulip")
def tulip():
    art = Art(420, 800)
    c, green = "#dd5a78", "#6f9a62"
    art.add(stem(((205, 790), (215, 640), (190, 450), (212, 280)), dark(green, 0.15), 15))
    art.add(turned(leaf(art, 420, 92, green, 0), -20, 200, 780), turned(leaf(art, 350, 84, light(green, 0.08), 0), 21, 208, 785))
    side = "M0,140 C-120,130 -128,-40 -92,-140 C-50,-100 -10,-60 10,20 Z"
    back = art.linear(0, -150, 0, 140, (0, c), (1, dark(c, 0.35)))
    front = art.linear(-60, -120, 40, 140, (0, light(c, 0.4)), (0.6, c), (1, dark(c, 0.2)))
    line = dict(stroke=dark(c, 0.4), stroke_opacity=0.6, stroke_width=2)
    flower = path("M-60,60 C-70,-60 -34,-130 0,-162 C34,-130 70,-60 60,60 Z", back, **line)
    flower += path(side, front, **line) + group(path(side, back, **line), transform="scale(-1 1)")
    flower += path("M0,142 C-76,130 -72,-20 0,-112 C72,-20 76,130 0,142 Z", front, **line)
    flower += path("M0,110 V-60 M-20,100 C-30,50 -24,0 -12,-40 M20,100 C30,50 24,0 12,-40", stroke=dark(c, 0.3), stroke_opacity=0.35, stroke_width=2.5, stroke_linecap="round")
    art.add(turned(flower, 3, 212, 180))
    return art


@picture(BOTANICALS, "Wreath")
def wreath():
    art = Art(1000, 1000)
    rng = random.Random(11)
    art.add(circle(500, 500, 370, "none", stroke="#8a6a48", stroke_width=9))
    for i in range(46):
        a = 360 * i / 46
        r = math.radians(a)
        x, y = 500 + 370 * math.sin(r), 500 - 370 * math.cos(r)
        c = rng.choice(["#6f9a62", "#86a886", "#557f56", "#9ab58a"])
        for side in (-1, 1):
            art.add(turned(leaf(art, rng.randint(98, 128), rng.randint(38, 48), c, 3), a + 90 + side * rng.uniform(34, 56), x, y))
    for a, kind, s in ((198, 0, 0.9), (222, 1, 1.0), (246, 2, 0.8), (174, 2, 0.72), (38, 1, 0.8), (58, 0, 0.66), (20, 2, 0.6)):
        r = math.radians(a)
        c, m = ((CORAL, "#f3cf6b"), ("#f6c4bc", "#e2a63a"), ("#f4efe2", "#e2a63a"))[kind]
        art.add(turned(blossom(art, c, m), a, 500 + 370 * math.sin(r), 500 - 370 * math.cos(r), s))
    for a in (152, 160, 262, 271, 76, 84):
        r = math.radians(a)
        x, y = 500 + (370 + (22 if a % 2 else -18)) * math.sin(r), 500 - (370 + (22 if a % 2 else -18)) * math.cos(r)
        art.add(circle(x, y, 15, art.radial(round(x - 5, 1), round(y - 5, 1), 20, (0, "#f59a92"), (1, "#a8272f"))))
    return art


@picture(BOTANICALS, "Corner Blossoms")
def corner():
    art = Art(700, 700)
    for line, sides in ((((90, 90), (260, 40), (420, 110), (660, 60)), 7), (((90, 90), (40, 260), (110, 420), (60, 660)), 7)):
        art.add(stem(line, "#7b8b5a", 6))
        for i in range(sides):
            x, y, a = along(line, 0.3 + 0.105 * i)
            for side in (-1, 1):
                c = "#7fa274" if (i + side) % 3 else "#a3bb8c"
                art.add(turned(leaf(art, 88 - 6 * i, 36 - 2 * i, c, 3), a + side * 50, x, y))
        x, y, a = along(line, 0.99)
        art.add(turned(leaf(art, 46, 22, "#a3bb8c", 2), a, x, y))
    for angle in (100, 135, 170):
        art.add(turned(leaf(art, 190, 66, "#6f9a62"), angle, 120, 120))
    for x, y, c, m, s, a in ((205, 100, "#f6c4bc", "#e2a63a", 0.78, 20), (100, 205, "#f4efe2", "#e2a63a", 0.78, 50), (120, 112, CORAL, "#f3cf6b", 1.02, 0)):
        art.add(turned(blossom(art, c, m), a, x, y, s))
    return art


def box(x, y, w, h):
    return f"M{x},{y} h{w} v{h} h{-w} Z "


@picture(BOTANICALS, "Frame Instant Photo")
def instant():
    art = Art(720, 860)
    d = "M22,14 H698 Q706,14 706,22 V838 Q706,846 698,846 H22 Q14,846 14,838 V22 Q14,14 22,14 Z " + box(64, 64, 592, 592)
    art.add(group(path(d, "#fbf9f4", fill_rule="evenodd"), filter=art.grain(0.18, 0.5)), path(d, stroke="#cfc9bd", stroke_width=2.5))
    art.add(path("M64,656 V64 H656", stroke="#8f887b", stroke_opacity=0.75, stroke_width=5), path("M656,64 V656 H64", stroke=WHITE, stroke_width=4))
    return art


@picture(BOTANICALS, "Frame Scalloped")
def scallop_frame():
    art = Art(1000, 800)
    nx, ny, step = 19, 15, 50
    x0, y0 = 25, 25
    d = f"M{x0},{y0} " + f"a25,22 0 0 1 {step},0 " * nx + f"a22,25 0 0 1 0,{step} " * ny + f"a25,22 0 0 1 {-step},0 " * nx + f"a22,25 0 0 1 0,{-step} " * ny + "Z "
    window = box(130, 130, 740, 540)
    dots = art.pattern(40, 40, circle(10, 10, 5, WHITE, opacity=0.8) + circle(30, 30, 5, WHITE, opacity=0.8))
    art.add(group(path(d + window, CORAL, fill_rule="evenodd") + path(d + window, dots, fill_rule="evenodd"), filter=art.grain(0.45)))
    art.add(path(box(104, 104, 792, 592) + window, CREAM, fill_rule="evenodd"), path(box(104, 104, 792, 592), stroke=dark(CORAL, 0.35), stroke_width=2.5),
            path(window, stroke=dark(CORAL, 0.35), stroke_width=2.5))
    art.add(stitches("M117,117 H883 V683 H117 Z", TEAL, 3.5, "13 9"))
    return art


@picture(BOTANICALS, "Frame Gold Oval")
def gold_oval():
    art = Art(800, 1000)
    oval = lambda rx, ry: f"M{400 - rx},500 a{rx},{ry} 0 1 0 {2 * rx},0 a{rx},{ry} 0 1 0 {-2 * rx},0 Z "
    g = "#d9ab4a"
    ring = lambda a, b, fill, **k: path(oval(*a) + oval(*b), fill, fill_rule="evenodd", **k)
    art.add(ring((388, 488), (300, 400), dark(g, 0.35)))
    art.add(ring((388, 488), (358, 458), g, filter=art.puffy(7, 9, 0.6)))
    slope = art.linear(120, 60, 680, 940, (0, dark(g, 0.45)), (0.3, light(g, 0.3)), (0.5, g), (0.75, light(g, 0.45)), (1, dark(g, 0.3)))
    art.add(ring((358, 458), (322, 422), slope), ring((322, 422), (300, 400), g, filter=art.puffy(5, 7, 0.6)))
    beads, n = "", 116
    lengths, total, last = [0], 0, None  # even steps round the oval
    for i in range(3601):
        t = 2 * math.pi * i / 3600
        p = (400 + 340 * math.cos(t), 500 + 440 * math.sin(t))
        if last:
            total += math.dist(p, last)
            lengths.append(total)
        last = p
    k = 0
    for i in range(n):
        while lengths[k] < total * i / n:
            k += 1
        t = 2 * math.pi * k / 3600
        beads += circle(400 + 340 * math.cos(t), 500 + 440 * math.sin(t), 9, light(g, 0.15))
    art.add(group(beads, filter=art.puffy(3, 6, 0.7)))
    return art


@picture(BOTANICALS, "Frame Wood")
def wood():
    art = Art(1000, 800)
    w, h, b = 984, 784, 104
    for i, (length, angle, x, y) in enumerate(((w, 0, 8, 8), (h, 90, 992, 8), (w, 180, 992, 792), (h, 270, 8, 792))):
        c = ("#b98a5a", "#a87a4c", "#ad7f50", "#b28455")[i]
        d = polygon([(0, 0), (length, 0), (length - b, b), (b, b)])
        rng = random.Random(40 + i)
        lines = ""
        for _ in range(17):
            y0 = rng.uniform(4, b - 4)
            s = rng.uniform(-5, 5)
            lines += path(f"M0,{y0:.1f} C{length * 0.3:.0f},{y0 + s:.1f} {length * 0.6:.0f},{y0 - s:.1f} {length},{y0 + s / 2:.1f}",
                          stroke=dark(c, 0.5), stroke_opacity=round(rng.uniform(0.15, 0.45), 2), stroke_width=round(rng.uniform(1, 3), 1))
        kx, ky = rng.uniform(length * 0.3, length * 0.7), rng.uniform(38, 66)
        for r in (17, 11, 5):
            lines += ellipse(kx, ky, r * 2, r * 0.8, mix(c, dark(c, 0.6), 0.75 - r / 30), stroke=dark(c, 0.5), stroke_opacity=0.5, stroke_width=1.5)
        plank = group(path(d, c) + lines, clip_path=art.clip(d), filter=art.grain(0.7, 0.012, 0.35, 5 + i))
        art.add(turned(plank + path(f"M{b},{b} H{length - b}", stroke=dark(c, 0.6), stroke_width=5)
                       + path(f"M0,2 H{length}", stroke=light(c, 0.45), stroke_opacity=0.6, stroke_width=4)
                       + path(f"M0,0 L{b},{b}", stroke=dark(c, 0.65), stroke_width=3), angle, x, y))
    return art


# ---- writing the files ----


def run(*command):
    subprocess.run([str(c) for c in command], check=True)


def draw(art, target, work):
    source = work / "picture.svg"
    drawn = work / "picture.png"
    source.write_text(art.svg())
    run("rsvg-convert", source, "-o", drawn)
    # Cut to what is drawn, with 2 clear pixels round it. PNG32 keeps the alpha channel whatever is in it.
    run("magick", drawn, "-trim", "+repage", "-bordercolor", "none", "-border", "2", "-strip",
        "-define", "png:exclude-chunks=date,time,bKGD", "-define", "png:compression-level=9", f"PNG32:{target}")


ICONS = {
    TAPE: ("#eaf3f1", [("Washi Tape Stripes", 50, 70, 92, -14), ("Pushpin Red", 34, 38, 42, 0), ("Paperclip Silver", 74, 38, 24, 18)]),
    RIBBONS: ("#fdf1e3", [("Gift Tag Kraft", 27, 46, 42, -10), ("Bow Red", 62, 62, 68, 6)]),
    STICKERS: ("#eef4fa", [("Star Yellow Felt", 66, 36, 58, 12), ("Heart Red Felt", 38, 62, 60, -10)]),
    BOTANICALS: ("#f7f3ea", [("Frame Gold Oval", 50, 50, 72, 0), ("Leaf Sprig", 24, 68, 38, -24), ("Daisy", 66, 74, 40, 0)]),
}


def draw_icon(folder, work):
    """The set's icon: a few of its pictures on a light square."""
    ground, parts = ICONS[folder]
    art = Art(400, 400)
    art.add(rect(0, 0, 400, 400, ground))
    for name, x, y, width, angle in parts:
        data = (OUT / folder / f"{name}.png").read_bytes()
        w, h = int.from_bytes(data[16:20], "big"), int.from_bytes(data[20:24], "big")
        tall = width * h / w
        image = f'<image x="{-width / 2}" y="{-tall / 2:.2f}" width="{width}" height="{tall:.2f}" xlink:href="data:image/png;base64,{base64.b64encode(data).decode()}"/>'
        art.add(turned(image, angle, x * 4, y * 4, 4))
    source = work / "icon.svg"
    drawn = work / "icon.png"
    source.write_text(art.svg())
    run("rsvg-convert", source, "-o", drawn)
    run("magick", drawn, "-resize", "100x100", "-strip", "-quality", "92", OUT / folder / "_sbmax.jpg")


def main():
    wanted = sys.argv[1:]
    unknown = set(wanted) - {name for _, name, _ in PICTURES}
    if unknown:
        sys.exit(f"no such picture: {', '.join(sorted(unknown))}")
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        for set_name, name, function in PICTURES:
            if wanted and name not in wanted:
                continue
            (OUT / set_name).mkdir(parents=True, exist_ok=True)
            draw(function(), OUT / set_name / f"{name}.png", work)
        for set_name in ICONS:
            draw_icon(set_name, work)


if __name__ == "__main__":
    main()
