"""Cut the sheets agy made into the app's icons: clears the magenta and writes one square PNG for each.

uv run --with pillow --with numpy cut.py <folder with the sheets> <picks.txt> <assets/Icons>
A line of picks.txt: <icon name> <sheet file> <column 0-3> <row 0-3>
"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

SIDE = 96


def cut(path):
    """Magenta to clear: how far red and blue both stand above green says how much backdrop shows."""
    a = np.asarray(Image.open(path).convert("RGB")).astype(float)
    back = np.array([255.0, 0.0, 255.0])
    m = np.clip((np.minimum(a[..., 0], a[..., 2]) - a[..., 1]) / 255.0, 0, 1)
    m = np.clip((m - 0.06) / 0.86, 0, 1)
    alpha = 1 - m
    safe = np.maximum(alpha, 0.02)[..., None]
    rgb = np.clip((a - back * m[..., None]) / safe, 0, 255)
    return Image.fromarray(np.dstack([rgb, alpha * 255]).round().astype("uint8"), "RGBA")


def squared(im):
    box = im.getchannel("A").point(lambda v: 255 if v > 40 else 0).getbbox()
    im = im.crop(box)
    side = round(max(im.size) * 1.02)
    out = Image.new("RGBA", (side, side))
    out.paste(im, ((side - im.width) // 2, (side - im.height) // 2))
    return out


sheets, picks, out = map(Path, sys.argv[1:4])
out.mkdir(parents=True, exist_ok=True)
read = {}
for line in picks.read_text().splitlines():
    if not line.strip():
        continue
    name, file, col, row = line.split()
    sheet = read.setdefault(file, None) or cut(sheets / file)
    read[file] = sheet
    w, h, c, r = sheet.width / 4, sheet.height / 4, int(col), int(row)
    one = squared(sheet.crop((round(c * w), round(r * h), round((c + 1) * w), round((r + 1) * h))))
    # Premultiplied, so clear pixels lend no colour to the edges.
    one = one.convert("RGBa").resize((SIDE, SIDE), Image.LANCZOS).convert("RGBA")
    # 256 colours are enough at this size, and make the files a third as large.
    one = one.quantize(256, method=Image.Quantize.FASTOCTREE)
    one.save(out / f"{name}.png", optimize=True)
