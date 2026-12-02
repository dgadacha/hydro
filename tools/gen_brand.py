#!/usr/bin/env python3
"""Makes every Hydro visual from the two approved sources.

Hydro is the public name of the engine; D2O stays its internal code name.

    python3 tools/gen_brand.py

Sources, in docs/assets/brand/source/, as they were handed over:
    hydro-symbol-source.png           the H, transparent, 1536 x 1024
    hydro-engine-wordmark-source.png  the H and "HYDRO / ENGINE", light text

Made in docs/assets/brand/:
    hydro-symbol.png                  the H, cropped, transparent
    hydro-symbol-mono-white.png       one color, for technical uses on dark
    hydro-symbol-mono-graphite.png    one color, on light
    hydro-<product>-on-dark.png       wordmarks with light text
    hydro-<product>-on-light.png      wordmarks with dark text
    hydro-studio-icon.png             the app icon, 256 px
    hydro-powered-by.png              "POWERED BY", lettered like "ENGINE": the launch screen of games
and studio/macos/Resources/AppIcon.png, the 1024 px app icon.

The second line of the wordmarks ("ENGINE", "STUDIO", "RUNTIME") is set in
SF Pro, expanded (width 130), medium weight: the closest match found on a
Mac to the line of the source. "HYDRO" and the H are the source pixels.
There is no vector master: nothing here is an SVG.

Needs Pillow and numpy, and macOS for SF Pro.
"""
import pathlib

import numpy as np
from PIL import Image, ImageDraw, ImageFilter, ImageFont

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = ROOT / "docs/assets/brand/source"
OUT = ROOT / "docs/assets/brand"

SF = "/System/Library/Fonts/SFNS.ttf"
GRAPHITE = (0x1C, 0x1C, 0x1E)
TEXT_LIGHT_MODE = ((0x1D, 0x1D, 0x1F), (0x63, 0x63, 0x66))  # name, product
PRODUCTS = ["ENGINE", "STUDIO", "RUNTIME"]

# Where things are in the wordmark source (2000 x 666).
TEXT_LEFT = 840            # everything right of it is text
LINE_TOP, LINE_CAP = 414, 48
LINE_LEFT = 865
LINE_GAP = 77              # space between the ink of two letters
LINE_COLOR = (210, 210, 210)


def sf(size, width=130, weight=520):
    font = ImageFont.truetype(SF, size)
    font.set_variation_by_axes([width, 28, 400, weight])
    return font


def glyph(letter, cap, scale=4):
    """One letter at a cap height of `cap` px, drawn large then reduced."""
    big = cap * scale
    box = sf(400).getbbox("E")
    font = sf(max(8, round(400 * big / (box[3] - box[1]))))
    canvas = (big * 5, big * 3)
    img = Image.new("L", canvas, 0)
    ImageDraw.Draw(img).text((big, big), letter, font=font, fill=255)
    e = Image.new("L", canvas, 0)
    ImageDraw.Draw(e).text((big, big), "E", font=font, fill=255)
    top, bottom = e.getbbox()[1], e.getbbox()[3]
    ink = img.getbbox()
    out = img.crop((ink[0], top, ink[2], bottom))
    return out.resize((max(1, round(out.width / scale)), cap), Image.LANCZOS)


def line(text):
    glyphs = [glyph(ch, LINE_CAP) for ch in text]
    out = Image.new("L", (sum(g.width for g in glyphs) + LINE_GAP * (len(glyphs) - 1), LINE_CAP), 0)
    x = 0
    for g in glyphs:
        out.paste(g, (x, 0))
        x += g.width + LINE_GAP
    return out


def trim(img, pad):
    box = img.getchannel("A").point(lambda v: 255 if v > 4 else 0).getbbox()
    box = (max(0, box[0] - pad), max(0, box[1] - pad), min(img.width, box[2] + pad), min(img.height, box[3] + pad))
    return img.crop(box)


def recolor(img, color, region=None):
    """Same alpha, one color, inside `region` (x0, y0, x1, y1) or everywhere."""
    out = img.copy()
    x0, y0, x1, y1 = region or (0, 0, img.width, img.height)
    part = out.crop((x0, y0, x1, y1))
    filled = Image.new("RGBA", part.size, color + (255,))
    filled.putalpha(part.getchannel("A"))
    out.paste(filled, (x0, y0))
    return out


def wordmarks():
    source = Image.open(SOURCE / "hydro-engine-wordmark-source.png").convert("RGBA")
    for product in PRODUCTS:
        mark = source.copy()
        # The source line goes; the new one is set at the same place.
        ImageDraw.Draw(mark).rectangle((TEXT_LEFT, LINE_TOP - 20, mark.width, LINE_TOP + LINE_CAP + 20), fill=(0, 0, 0, 0))
        text = line(product)
        mark.paste(Image.new("RGBA", text.size, LINE_COLOR + (255,)), (LINE_LEFT, LINE_TOP), text)
        name = product.lower()
        trim(mark, 32).save(OUT / f"hydro-{name}-on-dark.png", optimize=True)
        light = recolor(mark, TEXT_LIGHT_MODE[0], (TEXT_LEFT, 0, mark.width, LINE_TOP - 20))
        light = recolor(light, TEXT_LIGHT_MODE[1], (TEXT_LEFT, LINE_TOP - 20, mark.width, mark.height))
        trim(light, 32).save(OUT / f"hydro-{name}-on-light.png", optimize=True)


def symbol():
    h = trim(Image.open(SOURCE / "hydro-symbol-source.png").convert("RGBA"), 16)
    h.save(OUT / "hydro-symbol.png", optimize=True)
    recolor(h, (255, 255, 255)).save(OUT / "hydro-symbol-mono-white.png", optimize=True)
    recolor(h, GRAPHITE).save(OUT / "hydro-symbol-mono-graphite.png", optimize=True)
    return h


def squircle(size, inset, n=5.0, scale=4):
    """Mask of the macOS icon shape: a superellipse, edges smoothed."""
    big = size * scale
    half = (size - 2 * inset) * scale / 2
    c = (big - 1) / 2
    y, x = np.mgrid[0:big, 0:big]
    inside = (np.abs((x - c) / half) ** n + np.abs((y - c) / half) ** n) <= 1
    mask = Image.fromarray((inside * 255).astype(np.uint8))
    return mask.resize((size, size), Image.LANCZOS)


def app_icon(h):
    size, inset = 1024, 100
    shape = squircle(size, inset)
    # Graphite, a touch lighter at the top, like a lit surface.
    top, bottom = np.array([0x3A, 0x3A, 0x3D]), np.array([0x18, 0x18, 0x1A])
    t = np.linspace(0, 1, size)[:, None, None]
    gradient = (top * (1 - t) + bottom * t).repeat(size, axis=1).astype(np.uint8)
    body = Image.fromarray(gradient, "RGB").convert("RGBA")
    body.putalpha(shape)
    # A hairline of light along the edge, and the shadow macOS icons have.
    rim = Image.new("RGBA", (size, size), (255, 255, 255, 0))
    inner = shape.filter(ImageFilter.MinFilter(5))
    rim_alpha = Image.fromarray(((np.asarray(shape, dtype=np.int16) - np.asarray(inner, dtype=np.int16)).clip(0, 255) * 0.10).astype(np.uint8))
    rim.putalpha(rim_alpha)
    shadow = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    shadow.putalpha(shape.point(lambda v: int(v * 0.35)))
    shadow = shadow.transform(shadow.size, Image.AFFINE, (1, 0, 0, 0, 1, -12)).filter(ImageFilter.GaussianBlur(14))
    icon = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    icon.alpha_composite(shadow)
    icon.alpha_composite(body)
    icon.alpha_composite(rim)
    # The H, about three quarters of the body wide, centered.
    width = round((size - 2 * inset) * 0.74)
    mark = h.resize((width, round(h.height * width / h.width)), Image.LANCZOS)
    icon.alpha_composite(mark, ((size - mark.width) // 2, (size - mark.height) // 2))
    icon.save(ROOT / "studio/macos/Resources/AppIcon.png", optimize=True)
    icon.resize((256, 256), Image.LANCZOS).save(OUT / "hydro-studio-icon.png", optimize=True)


def powered_by():
    """"POWERED BY", set like "ENGINE" in the wordmarks (same letters, same
    cap height, same spacing), for the screen exported games open on."""
    words = [line(word) for word in ("POWERED", "BY")]
    space = LINE_GAP * 2
    text = Image.new("L", (sum(w.width for w in words) + space, LINE_CAP), 0)
    text.paste(words[0], (0, 0))
    text.paste(words[1], (words[0].width + space, 0))
    out = Image.new("RGBA", text.size, (255, 255, 255, 0))
    out.paste(Image.new("RGBA", text.size, LINE_COLOR + (255,)), (0, 0), text)
    out.save(OUT / "hydro-powered-by.png", optimize=True)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    wordmarks()
    powered_by()
    app_icon(symbol())
    print("brand written")
