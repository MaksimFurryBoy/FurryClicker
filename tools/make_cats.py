"""Готовит три спрайта кота для приложения.

Сложность в том, что у «подмигивающего» кота фон нарисован шахматкой с
водяными знаками — по яркости его не отделить. Поэтому силуэт берётся
с основного рисунка (позы одинаковые), а цвет — со своего исходника.

    python tools/make_cats.py
"""

import os

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SRC = os.path.join(ROOT, "tools", "source")
OUT = os.path.join(ROOT, "src", "img")
SIZE = 560
R = 12

INK = np.array([32, 34, 38], dtype=np.float32)
BODY = np.array([255, 255, 255], dtype=np.float32)
CHEEK = np.array([247, 170, 191], dtype=np.float32)

os.makedirs(OUT, exist_ok=True)


def prepare(path):
    """Белый фон, поля, обрезка по рисунку, квадрат SIZE×SIZE."""
    im = Image.open(path).convert("RGBA")
    im = Image.alpha_composite(Image.new("RGBA", im.size, (255, 255, 255, 255)), im)

    pad = max(24, int(max(im.size) * 0.06))
    canvas = Image.new("RGBA", (im.size[0] + pad * 2, im.size[1] + pad * 2), (255, 255, 255, 255))
    canvas.paste(im, (pad, pad))
    im = canvas

    rgb = np.asarray(im.convert("RGB")).astype(np.float32)
    lum = rgb @ np.array([0.299, 0.587, 0.114], dtype=np.float32)

    ys, xs = np.where(lum < 120)
    x0, x1, y0, y1 = xs.min(), xs.max(), ys.min(), ys.max()
    w, h = x1 - x0, y1 - y0
    p = int(max(w, h) * 0.04)
    x0, y0 = max(0, x0 - p), max(0, y0 - p)
    x1, y1 = min(im.size[0], x1 + p), min(im.size[1], y1 + p)
    im = im.crop((x0, y0, x1, y1))

    side = max(im.size)
    sq = Image.new("RGBA", (side, side), (255, 255, 255, 255))
    sq.paste(im, ((side - im.size[0]) // 2, (side - im.size[1]) // 2))
    sq = sq.resize((SIZE, SIZE), Image.LANCZOS)

    rgb = np.asarray(sq.convert("RGB")).astype(np.float32)
    return rgb, rgb @ np.array([0.299, 0.587, 0.114], dtype=np.float32)


def shape_mask(lum):
    """Силуэт: заливка фона от краёв с перекрытием узких щелей."""
    bg = float(np.median(np.concatenate([lum[:24, :].ravel(), lum[-24:, :].ravel(),
                                         lum[:, :24].ravel(), lum[:, -24:].ravel()])))
    thr = max(95.0, bg * 0.5)

    ink = ((lum < thr) * 255).astype(np.uint8)
    paper = Image.fromarray(((ink == 0) * 255).astype(np.uint8), "L")

    eroded = paper.filter(ImageFilter.MinFilter(2 * R + 1))
    seed = eroded.copy()
    ImageDraw.floodfill(seed, (0, 0), 128, thresh=0)
    core = ((np.asarray(seed) == 128) * 255).astype(np.uint8)
    grown = np.asarray(Image.fromarray(core, "L").filter(ImageFilter.MaxFilter(2 * R + 1))) == 255
    outside = grown & (np.asarray(paper) == 255)
    outside = np.asarray(
        Image.fromarray((outside * 255).astype(np.uint8), "L").filter(ImageFilter.MaxFilter(5))
    ) == 255

    sil = 1.0 - outside.astype(np.float32)
    sil = np.maximum(sil, (lum < thr).astype(np.float32))
    soft = Image.fromarray((sil * 255).astype(np.uint8), "L").filter(ImageFilter.GaussianBlur(1.2))
    return np.asarray(soft).astype(np.float32) / 255.0, thr


def paint(rgb, lum, alpha, ink_thr):
    ink_a = np.clip((ink_thr * 1.15 - lum) / (ink_thr * 0.9), 0, 1)
    sat = rgb[:, :, 0] - np.maximum(rgb[:, :, 1], rgb[:, :, 2])
    blush = np.clip((sat - 6) / 26.0, 0, 1) * (ink_a < 0.5)

    color = BODY[None, None, :] * (1 - ink_a[:, :, None]) + INK[None, None, :] * ink_a[:, :, None]
    color = color * (1 - blush[:, :, None]) + CHEEK[None, None, :] * blush[:, :, None]

    a = np.clip(alpha * 255.0, 0, 255)
    return Image.fromarray(np.dstack([color, a]).astype(np.uint8), "RGBA")


def preview(images):
    pad = 24
    w = len(images) * (SIZE + pad) + pad
    sheet = Image.new("RGBA", (w, SIZE * 2 + pad * 3), (255, 255, 255, 255))
    for i, img in enumerate(images.values()):
        x = pad + i * (SIZE + pad)
        sheet.alpha_composite(img, (x, pad))
        dark = Image.new("RGBA", (SIZE, SIZE), (14, 15, 17, 255))
        dark.alpha_composite(img)
        sheet.alpha_composite(dark, (x, SIZE + pad * 2))
    sheet.resize((w // 2, (SIZE * 2 + pad * 3) // 2), Image.LANCZOS).convert("RGB").save(
        os.path.join(OUT, "_preview.png")
    )


if __name__ == "__main__":
    cats = {}

    rgb_idle, lum_idle = prepare(os.path.join(SRC, "cat-idle.png"))
    alpha_idle, thr_idle = shape_mask(lum_idle)
    cats["idle"] = paint(rgb_idle, lum_idle, alpha_idle, thr_idle)

    rgb_run, lum_run = prepare(os.path.join(SRC, "cat-run.png"))
    alpha_run, thr_run = shape_mask(lum_run)
    cats["run"] = paint(rgb_run, lum_run, alpha_run, thr_run)

    # подмигивающий: силуэт берём с основного кота (чуть расширенный),
    # плюс собственные чёткие линии — так не теряется контур уха
    rgb_wink, lum_wink = prepare(os.path.join(SRC, "cat-wink.png"))
    idle_img = Image.fromarray((alpha_idle * 255).astype(np.uint8), "L")
    alpha_wink = np.asarray(idle_img.filter(ImageFilter.MaxFilter(9))).astype(np.float32) / 255.0
    cats["wink"] = paint(rgb_wink, lum_wink, alpha_wink, 170.0)

    for name, img in cats.items():
        img.save(os.path.join(OUT, f"cat-{name}.png"), optimize=True)
        print("saved", name, img.size)

    preview(cats)
