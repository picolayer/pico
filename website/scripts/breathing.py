"""Turns picolayer/assets' breathing.gif into a sprite the page animates with CSS.

    uv run --with pillow python -I website/scripts/breathing.py breathing.gif out.png '#00f0c8'

The GIF's frames last 60 or 120 ms. CSS `steps()` needs frames of one length, so each frame is
repeated once per 60 ms it lasts: a row of equal frames, in one colour on transparent. Prints the
frame count and the loop's length, which `src/style.css` uses.
"""

import sys

from PIL import Image, ImageSequence

src, out, colour = sys.argv[1], sys.argv[2], sys.argv[3].lstrip("#")
rgb = tuple(int(colour[i : i + 2], 16) for i in (0, 2, 4))

gif = Image.open(src)
slot = min(f.info.get("duration", 60) for f in ImageSequence.Iterator(gif))
frames = []
for frame in ImageSequence.Iterator(gif):
    rgba = frame.convert("RGBA")
    # The art is one colour on white: whatever isn't white is the dot.
    mask = Image.new("RGBA", rgba.size, (0, 0, 0, 0))
    px, mp = rgba.load(), mask.load()
    for y in range(rgba.height):
        for x in range(rgba.width):
            r, g, b, a = px[x, y]
            if a and (r, g, b) != (255, 255, 255):
                mp[x, y] = (*rgb, 255)
    frames += [mask] * round(frame.info.get("duration", slot) / slot)

w, h = gif.size
sheet = Image.new("RGBA", (w * len(frames), h), (0, 0, 0, 0))
for i, f in enumerate(frames):
    sheet.paste(f, (i * w, 0))
sheet.save(out, optimize=True)
print(f"{len(frames)} frames of {slot} ms, {len(frames) * slot} ms a loop, {w}x{h} each")
