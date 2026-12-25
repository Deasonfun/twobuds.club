#!/usr/bin/env python3
"""Convert any image into a 1970s white-phosphor CRT dithered PNG for public/wiki_img/.

Usage:
    python3 templates/convert_wiki_image.py path/to/photo.png NEW_ARTICLE_NAME
"""
import os
import sys
import numpy as np
from PIL import Image, ImageEnhance, ImageOps

BAYER4 = np.array([
    [ 0,  8,  2, 10],
    [12,  4, 14,  6],
    [ 3, 11,  1,  9],
    [15,  7, 13,  5],
], dtype=np.float32) / 16.0

PALETTE = np.array([
    [  8,  10,   9],
    [ 68,  78,  73],
    [158, 172, 165],
    [238, 246, 242],
], dtype=np.uint8)


def convert(src_path: str, stem: str) -> str:
    im = Image.open(src_path).convert("RGBA")
    bg = Image.new("RGBA", im.size, (8, 10, 9, 255))
    bg.alpha_composite(im)
    gray = bg.convert("L")
    gray = ImageOps.autocontrast(gray, cutoff=2)
    gray = ImageEnhance.Contrast(gray).enhance(1.25)

    w, h = gray.size
    scale = min(112.0 / w, 112.0 / h)
    nw, nh = max(24, int(round(w * scale))), max(24, int(round(h * scale)))
    small = gray.resize((nw, nh), Image.Resampling.BILINEAR)

    arr = np.array(small, dtype=np.float32) / 255.0
    bayer = np.tile(BAYER4, (nh // 4 + 1, nw // 4 + 1))[:nh, :nw]
    idx = np.clip(np.floor(arr * 3.0 + (bayer - 0.5) * 0.85 + 0.5), 0, 3).astype(np.int32)
    out = Image.fromarray(PALETTE[idx], "RGB")

    out_dir = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "public", "wiki_img")
    os.makedirs(out_dir, exist_ok=True)
    clean_stem = stem.upper().removesuffix(".PNG").removesuffix(".TXT")
    out_path = os.path.join(out_dir, f"{clean_stem}.png")
    out.save(out_path)
    return out_path


if __name__ == "__main__":
    if len(sys.argv) != 3:
        print("Usage: python3 templates/convert_wiki_image.py <input_image> <ARTICLE_STEM>")
        sys.exit(1)
    saved = convert(sys.argv[1], sys.argv[2])
    print("Saved 70s CRT image:", saved)
