# picolayer icon explorations

Twenty-one icons, in four rows. The first has seven, all in pico's teal: Pico's app icon as it ships today (the neon **circle**), the picolayer mark **refined**, the refined mark bigger and **in 3D**, three directions from the mark and the circle (**tile**, **pixel**, **pixel circle**), and the circle **in 3D**. Under them: seven **subtle 3D** icons, with much less depth than the 3D refined mark (among them the soft bevel on the circle, in white on black and in black on the light theme's teal), four **pixel** icons (a larger pixel mark, the soft bevel on both pixel designs, and the pixel mark in white on black), and three **white tiles**, the tile with the mark raised in white. The picolayer mark has four petals on the sides of a diamond, with a four-point star in the gap between them. Nothing here replaces a live icon yet: the GitHub org avatar and the app icons are unchanged.

![comparison](comparison.png)

## Colour

The colour is pico's teal **`#00F0C8`**, exactly as the apps ship it:

- `--accent` / `--neon` in `ui/src/app.css` (the dark theme, and the default accent).
- The dark appearance of `AccentColor` in the iPhone's asset catalog.
- `phone/scripts/icon.swift`, which draws the iPhone icon.

The light theme's teal, **`#0E9682`**, is used for `mark-refined-light.svg`, the transparent mark for light pages, and as the face of the black soft bevel icon (n). The other icons stay on dark or on the bright teal, the way the Pico app icon does.

`scripts/tokens-from-design-system.ts` builds the ramp and neutrals around `#00F0C8` with the design system builder (`~/Developer/design-systems`). Two notes on how it's used:

- The builder puts `#00F0C8` at step 200, because it is a light colour. So `build.mjs` pins the exact value as a constant and takes only the darker steps from the ramp.
- Near-black is the teal-tinted neutral 950, `#050C0A`.

## Variants

All icons are 1024×1024 full-bleed squares, so they work as the GitHub avatar and under any rounded mask. Each has an SVG source in `svg/` and PNGs in `png/<id>/` at 1024, 512, 256, 180, 128, 64, 32 and 16.

| | Variant | Idea | Fed by |
|---|---|---|---|
| a | **Circle, today** (`circle-current`) | Pico's app icon as it ships (`ui/src-tauri/icons/icon.svg`): black, with the neon ring by the prompt and its glow. The shipped file draws its own rounded face on macOS's 824 grid; here it is scaled to full bleed, as the iPhone's icon already is (`phone/scripts/icon.swift`), so it sits under the same mask as the rest. Here for comparison, unchanged. | — |
| b | **Refined** (`refined`) | The picolayer mark: rounded tips, smoother curves, flat teal on near-black. | — |
| c | **3D refined** (`refined-3d`) | The refined mark, bigger and spaced out, lit like the 3D circle. It fills 64% of the canvas instead of 57%, leaving about 18% clear on every side (inside Apple's icon safe area), and the petals sit further from the centre, so the gaps and the star between them are wider. It uses the 3D circle's lighting: the same near-black face, the same teal body from light at the top to dark at the bottom, the same shadows and faint teal light around it. Each petal is shaded as a raised piece, darker towards its edges, with a soft highlight on its upper-left slopes and a thin rim of light along its lower-right edge. The flat refined icon (b) is unchanged. | b · Refined, d · 3D circle |
| d | **3D circle** (`circle-3d`) | Today's ring as a solid teal torus, the way macOS and iOS icons have looked since Big Sur. It is lit from above: a lighter top and darker underside, rounded shading across the tube, one soft highlight on the upper left, a shadow cast onto a near-black face (as dark as today's circle), and a faint teal light spilling around it. | macOS / iOS Big Sur+ app icons |
| e | **Tile** (`tile`) | The colours flipped: a solid teal tile with the mark cut out in near-black. It is easy to spot in a Dock, a tab bar or a list of avatars. | Perplexity's turquoise, ChatGPT's single-colour mark |
| f | **Pixel** (`pixel`) | The mark sampled onto a 32px grid, so the 45° edges become clean staircases and the teal steps down row by row. The grid is offset half a cell, so the star's narrow rays stay open. | Mistral's pixel M and its gradient rows |
| g | **Pixel circle** (`circle-pixel`) | Today's ring on a grid 1.5× as coarse as the pixel mark's (48px cells instead of 32), so each pixel still reads at Dock and menu-bar sizes. A dim ring of cells around the outside stands in for the glow; the hole stays dark. The teal steps down a little on every row, a finer gradient than the pixel mark's. The ring's edges are moved to 190–310 (from 204–318) so it comes out three cells thick all round, with no notches or lone cells. 64px cells were tried too, but the ring then reads as a rounded square. | Mistral's gradient rows, f · Pixel |

### Subtle 3D

The refined mark (and in l, the circle) with only a little depth, after the Rex Mac app icon (a pale mark with a soft gradient and a soft shadow on a gradient face) and the [Better Stack iPhone app](https://apps.apple.com/app/better-stack-on-call/id6739978181) icon (flat white shapes on a flat colour, a soft shadow down and to the right, a hint of a bevel). Each has a soft gradient on the mark, a gentle bevel (a faint light along the edges that face up, a faint shade along the edges that face down) and a soft shadow under it: no gloss, no specular streak. The mark fills 60% of the canvas (the flat refined one, 57%). All of them are drawn by `raised()` in `build.mjs`.

| | Variant | Idea |
|---|---|---|
| h | **Soft** (`soft`) | The least depth: teal fading slightly darker towards the bottom, a faint light along the upper edges, a short soft shadow, on the refined icon's near-black. |
| i | **Soft bevel** (`soft-bevel`) | The same with a slightly wider, stronger bevel and a faint teal light around the mark. |
| j | **Soft, deep teal** (`soft-deep`) | The teal mark on a deep teal face instead of near-black, with a longer, softer shadow down and to the right, as on the Better Stack icon. |
| k | **Soft mint** (`soft-mint`) | The Rex treatment: a pale mint mark that turns teal towards the bottom, on a deep teal face that lightens towards the top left. |
| l | **Soft bevel circle** (`circle-soft-bevel`) | Today's ring, at the size it ships, with i's treatment: the teal gradient, a light along the edges that face up (the top of the ring and the bottom of the hole), a shade along the ones that face down, the soft shadow and the faint teal light. |
| m | **White soft bevel** (`soft-bevel-white`) | i's mark in white, cooling a little to a pale grey at the bottom, with a grey shade along its lower edges and a faint white light around it, on plain black (not the teal-tinted near-black). |
| n | **Black soft bevel** (`soft-bevel-black`) | i's mark in black, with a soft grey light along its upper edges and a deep teal shadow, on the light theme's teal (`#0E9682`), deepening a little towards the bottom. |

### Pixel

The pixel mark bigger, and both pixel designs with the soft bevel. All of them are on the grid `grid()` in `build.mjs` lays out, offset half a cell as for f and g.

| | Variant | Idea |
|---|---|---|
| o | **Pixel, large** (`pixel-large`) | f bigger: the mark at 68% of the canvas instead of 57%, on 36px cells instead of 32, so it reads as the same design scaled up (about as many cells across, each a little bigger). The teal steps down row by row as in f. |
| p | **Pixel, soft bevel** (`pixel-soft-bevel`) | o raised with i's soft bevel: each cell keeps its row's colour, the whole shape gets a tight light along the edges that face up (each step of the staircase catches it), a tight shade along the ones that face down, the soft shadow and the faint teal light. |
| q | **Pixel circle, soft bevel** (`circle-pixel-soft-bevel`) | g raised the same way. Its dim ring of cells already stands in for the glow, so it gets no blurred teal light. |
| r | **White pixel** (`pixel-white`) | o in white on plain black, stepping down row by row to a pale grey the way the teal one steps down. |

### White tile

The tile (e) with the mark in white instead of cut out, sitting a little above the teal on a soft shadow, and bigger: 66% of the canvas instead of 57%, about 17% clear on each side. Pico's teal is light, so white on it is low-contrast; the shadow carries the edge, and t deepens the teal to help.

| | Variant | Idea |
|---|---|---|
| s | **White tile, raised** (`tile-white-raised`) | A white that cools slightly towards the bottom and a faint teal shade along the lower edges, so each petal reads as a raised piece. |
| t | **White tile, deeper** (`tile-white-deep`) | s on a teal that deepens towards the bottom, for more contrast with the white. |
| u | **White tile, large** (`tile-white-large`) | s at 70% of the canvas, 15% clear on each side, about as big as it can go inside the icon grid's safe area. |

The flat white tile (flat white on the bright teal, with no bevel) was dropped.

The comparison sheet shows every icon at 240px, then at 64 (Dock), 32 and 16px (menu bar, tabs) under the squircle, and at 48px in a circle, the way X shows an avatar in the timeline. Each row has a dark band (pico's black) and a light band: the options so far (a–g), subtle 3D (h–n), pixel (o–r) and white tile (s–u). The list of variants, their names and their letters is `scripts/variants.mjs`.

The layers and spark directions from an earlier round were dropped.

## As a profile picture on X

`bun scripts/export.mjs ~/Downloads/picolayer-icons` writes every option on the sheet as a PNG named by its letter and what it is (`i-soft-bevel-teal-mark-on-black.png`): 1024×1024 in the folder, 400×400 (X's profile picture size) in `400x400/`, and `x-preview.png`, every option cropped to a circle on X's dark and light backgrounds, at 200, 48 and 32px. X crops avatars to the circle inside the square; every icon here is a full-bleed square with its mark well inside that circle (the biggest marks, u and o–r, reach about 70% of the canvas across, and the corners of the pixel circle's dim glow cells in g and q about 80%), so the files are the icons as they are, with nothing cut off.

## What other AI brands are doing

| Brand | What the mark is going for | Used in |
|---|---|---|
| **Claude** (Anthropic) | An uneven spark or asterisk, drawn as if by hand, in warm terracotta. Its trademark filing calls it a "creative spark". It deliberately looks nothing like the cold blue of tech. [DesignRush](https://www.designrush.com/best-designs/logo/claude-logo-design-the-ai-mark-built-to-look-none-of-its-rivals) · [1000logos](https://1000logos.net/claude-logo/) | — (the spark direction was dropped) |
| **Gemini** (Google) | A four-point "spark" with rounded points. In 2025 it moved to Google's four-colour gradient, so it reads as part of the Google family. [9to5Google](https://9to5google.com/2025/06/30/new-gemini-icon/) · [Creative Bloq](https://www.creativebloq.com/design/logos-icons/googles-new-gemini-logo-finally-feels-part-of-the-family) | — (the spark direction was dropped) |
| **OpenAI / ChatGPT** | The 2025 refresh kept the blossom but made its strokes even and its centre more open. It is single-colour and used sparingly. The wordmark, the OpenAI Sans typeface and a pulsing "voice" dot carry more of the identity. [Wallpaper](https://wallpaper.com/tech/openai-has-undergone-its-first-ever-rebrand-giving-fresh-life-to-chatgpt-interactions) · [Fast Company](https://www.fastcompany.com/91273217/open-ai-rebrand-chat-gpt-logo) | e · Tile (one colour, no effects) |
| **Perplexity** | Outlined rectangles that combine a cursor, an asterisk for citations and an open book, by Smith & Diction. It is shown mostly in turquoise on dark, or the reverse. [Smith & Diction](https://medium.com/smith-diction/branding-perplexity-ai-70eb2cb2ef48) · [brand hub](https://www.perplexity.ai/hub/brand) | e · Tile |
| **Cursor** | A cube with a cursor in it. The refresh, made with Chimera, kept it but softened the corners and opened a gap between the cursor and the walls. The mark comes as 2D by default and 2.5D for large uses. [Cursor brand](https://cursor.com/brand) · [Design Compass](https://designcompass.org/en/2025/11/27/typographically-focused-branding-of-ai-tool-cursors/) | c · 3D refined, d · 3D circle (depth for large uses) |
| **Raycast** | They tried glass cubes and magnifiers for a 3D icon, then settled on a keycap, for the keyboard. It is tactile and built from flat faces. [Raycast blog](https://raycast.com/blog/a-fresh-look-and-feel) | c · 3D refined, d · 3D circle |
| **Mistral** | A pixel-built M with gradient rows from yellow to red, by Sylvain Boyer Studio. It suggests modular building and nods to 8-bit games. [Mistral brand](https://mistral.ai/brand) · [Logos-World](https://logos-world.net/mistral-ai-unveils-new-logo-and-brand-identity/) | f · Pixel, g · Pixel circle, o–r |
| **Linear** | A wordmark first. Its icon is a simple "chip" for small places, and app icon refreshes come with each UI reset. It shows restraint more than ornament. [Linear brand](https://linear.app/brand) · [Linear changelog](https://linear.app/changelog/2024-03-20-new-linear-ui) | b · Refined (restraint), e · Tile (the chip) |

What they share:

- Most of them are **one flat colour** and look good at 16px.
- Depth, where it exists, comes from **flat planes** (Cursor 2.5D, Raycast) rather than glossy effects. The 3D refined mark and the 3D circle go further than they do, towards Apple's own icons.
- The four-point **spark** has become the shorthand for "AI", which is why the spark direction was dropped: legible, but the least distinctive.

## Geometry

`scripts/geometry.mjs` rebuilds the mark from parameters. It keeps the original's straight outer edges, proportions and gaps, rounds the sharp tips, and lets the inner curves flow into them. It also samples the petals as polygons for the pixel grid (`petalPolygons`). The circles are drawn in `build.mjs`. The 3D refined mark uses the same geometry with the petals pushed out (`D` 340 instead of 317.45). `pixelMark()` in `build.mjs` samples the mark onto a grid at a given cell size and fill (f at 32px and 57%, o–r at 36px and 68%). `svg/mark-refined.svg` and `svg/mark-refined-light.svg` are the mark alone, on a transparent background.

## Originals

| File | What it is |
|---|---|
| `originals/org-avatar-github.png` | The org avatar as GitHub serves it today (460×460): `#16C484` on black. |
| `originals/picolayer-mark.svg` | The same mark as a vector, from `picolayer/hardening-bot` → `static/logo.svg`. |
| `originals/pico-app-icon.svg` | Pico's Mac app icon as it ships, copied from `ui/src-tauri/icons/icon.svg`: the neon circle. |

## Rebuild

```sh
bun scripts/tokens-from-design-system.ts   # only when the design system changes → tokens.json
bun scripts/build.mjs                      # → svg/
bun scripts/render.mjs                     # → png/ and comparison.png (headless Chrome + sips)
bun scripts/export.mjs <folder>            # → <folder>/*.png (1024), <folder>/400x400/, <folder>/x-preview.png
```
