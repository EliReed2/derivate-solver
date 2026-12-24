#!/usr/bin/env python3
"""The last frame of every video step shows the core's symbols and nothing else.

Reads each rendered PNG and requires ink inside every symbol's place in the
scene file, and none outside those places. Needs Pillow, so it runs in
.venv-manim after a render; `tests/manim/test_manim.py` ties the committed
files to that render by hash.

    .venv-manim/bin/python tests/manim/ink_check.py
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
PAD = 3  # scene pixels of slack for line width and antialiasing


def faults(scene, png):
    out = []
    for i, step in enumerate(scene["steps"]):
        im = Image.open(png(i)).convert("L").point(lambda v: 255 if v > 60 else 0)
        k = im.width // scene["width"]
        for g in step["glyphs"]:
            w, h = g["w"] // 2 + PAD, g["h"] // 2 + PAD
            place = [(g["x"] - w) * k, (g["y"] - h) * k, (g["x"] + w) * k, (g["y"] + h) * k]
            if not im.crop(place).getbbox():
                out.append(f"{scene['id']} step {i + 1}: nothing drawn for {g['text'] or g['kind']}")
        for g in step["glyphs"]:
            w, h = g["w"] // 2 + PAD, g["h"] // 2 + PAD
            place = [(g["x"] - w) * k, (g["y"] - h) * k, (g["x"] + w) * k, (g["y"] + h) * k]
            ImageDraw.Draw(im).rectangle(place, fill=0)
        if im.getbbox():
            out.append(f"{scene['id']} step {i + 1}: ink where the core puts nothing, at {im.getbbox()}")
    return out


def main():
    found = []
    for path in sorted((ROOT / "deck" / "scenes").glob("*.json")):
        scene = json.loads(path.read_text())
        for mode in ("light", "dark"):
            found += faults(scene, lambda i: ROOT / "deck" / "media" / scene["id"] / mode / f"step-{i + 1:02d}.png")
    print("\n".join(found) or "every final frame shows the core's symbols and nothing else")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
