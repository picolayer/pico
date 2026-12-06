# picolayer icon explorations

The picolayer mark has four petals on the sides of a diamond, with a four-point star in the gap between them. This folder has the **refined** version of that mark in pico's teal, plus four directions that start from it. Nothing here replaces a live icon yet: the GitHub org avatar and the app icons are unchanged.

![comparison](comparison.png)

## Colour

The colour is pico's teal **`#00F0C8`**, exactly as the apps ship it:

- `--accent` / `--neon` in `ui/src/app.css` (the dark theme, and the default accent).
- The dark appearance of `AccentColor` in the iPhone's asset catalog.
- `phone/scripts/icon.swift`, which draws the iPhone icon.

The light theme's teal, **`#0E9682`**, is used only for `mark-refined-light.svg`, the transparent mark for light pages. The icons stay on dark, the way the Pico app icon does.

`scripts/tokens-from-design-system.ts` builds the ramp and neutrals around `#00F0C8` with the design system builder (`~/Developer/design-systems`). Two notes on how it's used:

- The builder puts `#00F0C8` at step 200, because it is a light colour. So `build.mjs` pins the exact value as a constant and takes only the darker steps from the ramp.
- Near-black is the teal-tinted neutral 950, `#050C0A`.

## Variants

All icons are 1024×1024 full-bleed squares, so they work as the GitHub avatar and under any rounded mask. Each has an SVG source in `svg/` and PNGs in `png/<id>/` at 1024, 512, 256, 180, 128, 64, 32 and 16.

| | Variant | Idea | Fed by |
|---|---|---|---|
| a | **Refined** (`a-refined`) | The mark as it is today: rounded tips, smoother curves, flat teal on near-black. | — |
| b | **Layers** (`b-layers`) | The name, literally: three sheets of the mark stacked downwards, from teal to deep teal. A hairline of background separates each sheet from the one below, so they read as layers rather than a 3D extrusion. All the depth comes from flat planes, with no gradients. | Cursor's 2.5D cube, Raycast's keycap |
| c | **Spark** (`c-spark`) | The star the petals leave between them becomes the mark, and the petals drop out. Its sides pass through the tops of the petals' inner curves, and its points run out to where the gaps end. A faint teal glow sits behind it. It is the boldest at 16px, but it says "AI" in the same way everyone else does. | Claude's spark, Gemini's four-point spark |
| d | **Tile** (`d-tile`) | The colours flipped: a solid teal tile with the mark cut out in near-black. It is easy to spot in a Dock, a tab bar or a list of avatars. | Perplexity's turquoise, ChatGPT's single-colour mark |
| e | **Pixel** (`e-pixel`) | The mark sampled onto a 32px grid, so the 45° edges become clean staircases and the teal steps down row by row. The grid is offset half a cell, so the star's narrow rays stay open. | Mistral's pixel M and its gradient rows |

The comparison sheet shows every icon at 240, 64, 32 and 16px, on a dark band (pico's black) and a light band.

## What other AI brands are doing

| Brand | What the mark is going for | Used in |
|---|---|---|
| **Claude** (Anthropic) | An uneven spark or asterisk, drawn as if by hand, in warm terracotta. Its trademark filing calls it a "creative spark". It deliberately looks nothing like the cold blue of tech. [DesignRush](https://www.designrush.com/best-designs/logo/claude-logo-design-the-ai-mark-built-to-look-none-of-its-rivals) · [1000logos](https://1000logos.net/claude-logo/) | c · Spark |
| **Gemini** (Google) | A four-point "spark" with rounded points. In 2025 it moved to Google's four-colour gradient, so it reads as part of the Google family. [9to5Google](https://9to5google.com/2025/06/30/new-gemini-icon/) · [Creative Bloq](https://www.creativebloq.com/design/logos-icons/googles-new-gemini-logo-finally-feels-part-of-the-family) | c · Spark |
| **OpenAI / ChatGPT** | The 2025 refresh kept the blossom but made its strokes even and its centre more open. It is single-colour and used sparingly. The wordmark, the OpenAI Sans typeface and a pulsing "voice" dot carry more of the identity. [Wallpaper](https://wallpaper.com/tech/openai-has-undergone-its-first-ever-rebrand-giving-fresh-life-to-chatgpt-interactions) · [Fast Company](https://www.fastcompany.com/91273217/open-ai-rebrand-chat-gpt-logo) | d · Tile (one colour, no effects) |
| **Perplexity** | Outlined rectangles that combine a cursor, an asterisk for citations and an open book, by Smith & Diction. It is shown mostly in turquoise on dark, or the reverse. [Smith & Diction](https://medium.com/smith-diction/branding-perplexity-ai-70eb2cb2ef48) · [brand hub](https://www.perplexity.ai/hub/brand) | d · Tile |
| **Cursor** | A cube with a cursor in it. The refresh, made with Chimera, kept it but softened the corners and opened a gap between the cursor and the walls. The mark comes as 2D by default and 2.5D for large uses. [Cursor brand](https://cursor.com/brand) · [Design Compass](https://designcompass.org/en/2025/11/27/typographically-focused-branding-of-ai-tool-cursors/) | b · Layers |
| **Raycast** | They tried glass cubes and magnifiers for a 3D icon, then settled on a keycap, for the keyboard. It is tactile and built from flat faces. [Raycast blog](https://raycast.com/blog/a-fresh-look-and-feel) | b · Layers |
| **Mistral** | A pixel-built M with gradient rows from yellow to red, by Sylvain Boyer Studio. It suggests modular building and nods to 8-bit games. [Mistral brand](https://mistral.ai/brand) · [Logos-World](https://logos-world.net/mistral-ai-unveils-new-logo-and-brand-identity/) | e · Pixel |
| **Linear** | A wordmark first. Its icon is a simple "chip" for small places, and app icon refreshes come with each UI reset. It shows restraint more than ornament. [Linear brand](https://linear.app/brand) · [Linear changelog](https://linear.app/changelog/2024-03-20-new-linear-ui) | a · Refined (restraint), d · Tile (the chip) |

What they share:

- Most of them are **one flat colour** and look good at 16px.
- Depth, where it exists, comes from **flat planes** (Cursor 2.5D, Raycast) rather than glossy effects.
- The four-point **spark** has become the shorthand for "AI". That makes c instantly legible, but also the least distinctive.

## Geometry

`scripts/geometry.mjs` rebuilds the mark from parameters. It keeps the original's straight outer edges, proportions and gaps, rounds the sharp tips, and lets the inner curves flow into them. It also draws the star on its own (`starPath`) and samples the petals as polygons for the pixel grid (`petalPolygons`). `svg/mark-refined.svg` and `svg/mark-refined-light.svg` are the mark alone, on a transparent background.

## Originals

| File | What it is |
|---|---|
| `originals/org-avatar-github.png` | The org avatar as GitHub serves it today (460×460): `#16C484` on black. |
| `originals/picolayer-mark.svg` | The same mark as a vector, from `picolayer/hardening-bot` → `static/logo.svg`. |

## Rebuild

```sh
bun scripts/tokens-from-design-system.ts   # only when the design system changes → tokens.json
bun scripts/build.mjs                      # → svg/
bun scripts/render.mjs                     # → png/ and comparison.png (headless Chrome + sips)
```
